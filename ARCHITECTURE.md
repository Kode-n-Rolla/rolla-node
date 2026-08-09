# Rolla-Node Architecture

## Document Status

This document describes the current high-level architecture of `rolla-node`.

It is intended to guide:

* implementation decisions;
* milestone planning;
* security analysis;
* protocol design;
* coding-agent behavior;
* future architectural reviews.

This document is not a complete wire-protocol specification. Detailed Braided Message Log semantics are defined separately in [`BRAIDED_LOG.md`](BRAIDED_LOG.md), while adversaries, assumptions, and residual risks are defined in [`THREAT_MODEL.md`](THREAT_MODEL.md).

## Decision Labels

Architectural decisions use the following labels:

* **Fixed** — accepted as part of the current design and should not be changed without an explicit architecture review;
* **Provisional** — the current preferred solution, but it may be revised before or during the relevant milestone;
* **Open** — intentionally unresolved and must be decided before the dependent implementation begins.

## System Scope

Rolla-Node is a two-party ephemeral P2P messenger implemented as a local Rust node.

The initial architecture supports:

* exactly two participants per chat;
* one active chat per node process;
* a separate cryptographic identity for each chat;
* authenticated encrypted peer communication through a transport abstraction;
* application-layer encrypted and signed message records;
* independent author-owned message logs;
* offline local message creation;
* reconnect synchronization;
* encrypted local persistence;
* passphrase-protected key storage;
* fixed chat expiration;
* an interactive terminal interface.

The initial architecture does not include:

* group chats;
* multiple simultaneous chats in one process;
* third-party offline message storage;
* a central account system;
* browser-based cryptography;
* attachments;
* voice or video communication;
* blockchain components;
* universal NAT traversal;
* network-level anonymity;
* post-compromise security.

These exclusions are documented in more detail in [`NOT_NOW.md`](NOT_NOW.md).

---

# 1. System Context

## 1.1 Initial Terminal Architecture

The first working versions use the terminal as the user interface.

```text
┌──────────────────────────────────────────────┐
│                  Terminal                    │
│                                              │
│  - passphrase input                          │
│  - peer fingerprint confirmation             │
│  - outgoing message input                    │
│  - incoming message display                  │
│  - status and error display                  │
└──────────────────────┬───────────────────────┘
                       │ local commands/events
                       ▼
┌──────────────────────────────────────────────┐
│              Rolla Rust Node                 │
│                                              │
│  - runtime and state ownership               │
│  - identity and key management               │
│  - invitation handling                       │
│  - message creation and validation           │
│  - Braided Message Log                       │
│  - transport abstraction                     │
│  - synchronization                           │
│  - encrypted storage                         │
│  - TTL enforcement                           │
└──────────────────────┬───────────────────────┘
                       │ authenticated encrypted
                       │ peer transport
                       ▼
                 Remote Rolla Node
```

The terminal process and the `rolla-node` are initially part of the same executable.

**Decision: Fixed**

## 1.2 Planned Browser Architecture

A later release introduces a local browser interface.

```text
Browser UI
    ↕ loopback-only HTTP/WebSocket API
Local Rolla Rust Node
    ↕ authenticated encrypted peer transport
Remote Rolla Rust Node
```

The browser is not a P2P participant and does not own cryptographic keys.

The browser may see:

* plaintext currently displayed to the user;
* text entered by the user;
* peer alias and fingerprint;
* connection status;
* remaining chat lifetime.

The browser must not receive:

* the vault passphrase;
* private identity keys;
* chat encryption secrets;
* the local storage key;
* direct access to the encrypted vault;
* authority to bypass protocol validation.

**Decision: Fixed**

The localhost API design, authentication mechanism, and browser security controls remain open until the browser-interface milestone.

---

# 2. Architectural Principles

## 2.1 The Rust Node Is the Security Boundary

All security-critical operations are performed inside the local Rust node:

```text
key derivation
vault decryption
identity management
peer authentication
message encryption
message signatures
record validation
replay protection
Braided Message Log validation
local storage
synchronization
expiration
export filtering
```

The user interface submits commands and displays results but does not independently implement protocol rules.

**Decision: Fixed**

## 2.2 One Active Chat per Process

The initial node process manages exactly one active chat.

```text
one node process
    └── one chat
        ├── one local participant
        └── one remote participant
```

This avoids prematurely introducing:

* multi-chat routing;
* shared transport identities;
* multiple concurrent chat lifecycles;
* shared key-vault scheduling;
* cross-chat resource management;
* complicated UI state.

Multi-chat management may later be added through a supervisor architecture.

**Decision: Fixed for the initial protocol release**

## 2.3 Single Owner of Mutable Runtime State

The main runtime component owns mutable protocol state.

The architecture should avoid distributing shared mutable state through unrelated tasks using a global structure such as:

```rust
Arc<Mutex<NodeState>>
```

The preferred model is an actor-like runtime:

```text
NodeRuntime
    owns:
        network state
        chat lifecycle state
        sequence state
        Lamport state
        peer checkpoint
        pending protocol operations
        expiration state
```

Other components communicate with the runtime through bounded command and event channels.

**Decision: Provisional**

This model may be adjusted if the selected networking library requires a different ownership structure, but mutable protocol state must still have an explicit owner.

## 2.4 Bounded Concurrency

Rolla-Node must not create unbounded:

* tasks;
* queues;
* retries;
* pending requests;
* synchronization batches;
* memory allocations;
* peer connections.

Every externally influenced queue or allocation must have an explicit limit.

**Decision: Fixed**

---

# 3. Main Components

## 3.1 Terminal Interface

Responsibilities:

* request the vault passphrase;
* create or join a chat;
* display the local alias;
* display the peer fingerprint;
* request explicit peer approval;
* accept outgoing message text;
* display incoming messages;
* display connection and synchronization state;
* request graceful shutdown;
* request export of local messages.

The terminal interface must not:

* perform encryption independently;
* validate peer records independently;
* write plaintext message history to disk;
* log the passphrase;
* pass the password through command-line arguments.

**Decision: Fixed**

## 3.2 Node Runtime

The `NodeRuntime` coordinates the application.

Responsibilities:

* own the active chat state;
* own the networking event loop;
* process terminal commands;
* process incoming protocol events;
* coordinate message creation;
* coordinate record validation;
* update the Braided Message Log;
* request storage operations;
* coordinate synchronization;
* enforce lifecycle transitions;
* trigger expiration;
* perform graceful shutdown.

Conceptually:

```rust
loop {
    select {
        network_event => handle_network_event(),
        user_command => handle_user_command(),
        storage_result => handle_storage_result(),
        expiration_event => handle_expiration(),
        shutdown_signal => handle_shutdown(),
    }
}
```

The exact *Rust* implementation is intentionally not fixed in this document.

**Decision: Provisional**

## 3.3 Protocol Layer

Responsibilities:

* define versioned protocol objects;
* define canonical validation rules;
* define invitation semantics;
* define identity-binding semantics;
* define message-record semantics;
* define synchronization requests and responses;
* define typed protocol errors;
* reject unsupported protocol versions.

The protocol layer must not depend on terminal rendering or browser behavior.

**Decision: Fixed**

## 3.4 Cryptography Layer

Responsibilities:

* generate random key material;
* derive vault-unlock keys;
* encrypt and decrypt the vault;
* derive purpose-specific chat keys;
* encrypt and decrypt message payloads;
* encrypt and decrypt local storage envelopes;
* create and verify signatures;
* calculate message and checkpoint hashes;
* securely compare authentication values;
* apply best-effort zeroization where appropriate.

Rolla-Node must not implement custom cryptographic primitives.

**Decision: Fixed**

Exact algorithms and crate selections remain provisional until reviewed before implementation.

## 3.5 Networking and Transport Layer

Responsibilities:

* listen for peer connections;
* dial an expected peer;
* establish transport sessions, including authenticated encrypted sessions when supported by the selected transport;
* expose authenticated peer identity to the runtime;
* encode and decode bounded protocol frames;
* send protocol requests and responses;
* report connection lifecycle events;
* apply request timeouts;
* reject unexpected peers.

The application protocol must depend on a transport abstraction rather than a concrete networking library.

Conceptually:

```text
Application / NodeRuntime
    ↓
Peer Session / Protocol
    ↓
bounded application frames
    ↓
Transport abstraction
    ├── initial direct TCP local/LAN transport
    └── future web-like TLS/WebSocket transport
```

The transport abstraction is responsible for moving bounded byte frames between peers. The protocol layer remains responsible for versioning, validation, message encryption, signatures, synchronization semantics, and application-level peer binding as those milestones are implemented.

The initial networking layer does not require:

* distributed discovery;
* DHT;
* pub/sub;
* gossip protocols;
* multiple peers;
* automatic topology management.

**Decision: Fixed**

The initial direct transport is TCP for implementation simplicity and controlled local/LAN testing.

TCP does not provide transport confidentiality or protocol-fingerprint resistance by itself. It is used first to establish the transport boundary, bounded frame handling, connection lifecycle behavior, and error handling before adding stronger transports.

A future web-like TLS/WebSocket transport may be added to reduce reliance on a stable custom protocol fingerprint.

This abstraction does not guarantee anonymity, peer-relationship privacy, traffic padding, cover traffic, censorship resistance, or indistinguishability from normal browser traffic.

**Decision: Provisional**

## 3.6 Braided Message Log

Responsibilities:

* maintain the local author chain;
* maintain the in-memory remote author chain when available;
* validate author sequence progression;
* validate `previous_author_hash`;
* validate `observed_peer_hash`;
* maintain Lamport-clock state;
* detect duplicates;
* detect same-author equivocation;
* detect rollback relative to checkpoints;
* merge both logs into a deterministic view;
* expose synchronization heads and checkpoints.

Detailed rules belong in [`BRAIDED_LOG.md`](BRAIDED_LOG.md).

**Decision: Fixed**

## 3.7 Storage Layer

Responsibilities:

* persist the encrypted key vault;
* persist encrypted local message envelopes;
* persist local author-log state;
* persist the latest accepted remote checkpoint;
* persist chat expiration state;
* persist synchronization metadata;
* recover state after restart;
* detect corrupted encrypted records;
* delete expired chat data;
* perform atomic or recoverable state updates.

The initial storage engine has not yet been selected.

Possible candidates include:

* SQLite;
* an embedded key-value database;
* a small purpose-built encrypted file layout.

**Decision: Open**

The selected storage engine must work on Windows, Linux, and macOS.

## 3.8 Expiration Manager

Responsibilities:

* track the active chat expiration time;
* prevent new messages after expiration;
* reject synchronization after expiration;
* trigger local record deletion;
* trigger deletion of per-chat secrets;
* mark the chat as destroyed;
* perform expiration checks during startup;
* tolerate application restart.

The expiration manager may be part of the main runtime rather than a separate task.

**Decision: Provisional**

## 3.9 Storage Worker

Storage operations may be delegated to a dedicated worker through a bounded channel to prevent blocking the networking event loop.

```text
NodeRuntime
    ↓ bounded storage command
StorageWorker
    ↓ encrypted database/files
Local filesystem
```

The need for a separate worker depends on the selected storage implementation.

**Decision: Provisional**

---

# 4. Trust Boundaries

## 4.1 Terminal Boundary

The terminal is trusted to collect the passphrase and display plaintext during the initial client phase.

Risks include:

* terminal history;
* shell command history;
* clipboard capture;
* terminal logging;
* screen capture;
* malware on the host.

The passphrase must be read through a non-echoing input mechanism and must never be accepted as a normal command-line argument.

## 4.2 Browser Boundary

The future browser UI is less trusted than the Rust node.

The browser receives only the minimum data required for display and interaction.

The future API must:

* bind only to loopback interfaces;
* authenticate the browser session;
* validate request origin;
* reject unauthorized WebSocket connections;
* avoid loading remote frontend assets;
* avoid exposing cryptographic operations directly.

Detailed browser threats belong in [`THREAT_MODEL.md`](THREAT_MODEL.md).

## 4.3 Network Boundary

All incoming network data is untrusted, including data received after a transport connection has been authenticated.

A legitimate peer may still send:

* malformed records;
* oversized records;
* invalid signatures;
* conflicting history;
* unsupported versions;
* excessive requests;
* intentionally expensive inputs.

Transport authentication does not make protocol input trusted.

**Decision: Fixed**

## 4.4 Peer Boundary

The remote peer owns legitimate cryptographic keys for its own identity.

Therefore, the peer can validly sign malicious or conflicting data using its own key.

Rolla-Node must distinguish:

```text
forgery by a third party
```

from:

```text
misbehavior by the legitimate author
```

The Braided Message Log detects certain forms of peer equivocation and rollback relative to accepted checkpoints, but it cannot prevent a peer from creating conflicting signed records.

## 4.5 Filesystem Boundary

The local filesystem is not assumed to preserve confidentiality.

An attacker may obtain copies of:

* the encrypted vault;
* the encrypted message database;
* temporary files;
* backups;
* filesystem metadata.

The passphrase-protected vault and local storage encryption layer are intended to protect data confidentiality when the attacker does not know the passphrase and does not control the running process.

## 4.6 Relay Boundary

A future relay is not trusted with plaintext or chat keys.

A relay may observe:

* peer IP addresses;
* connection timing;
* duration;
* traffic volume;
* relay identifiers.

A relay may:

* refuse service;
* terminate connections;
* delay traffic;
* replay transport bytes;
* perform resource exhaustion attempts.

End-to-end application-layer message protection remains required when a relay is used.

---

# 5. Identity Model

## 5.1 Per-Chat Identities

Each chat creates fresh cryptographic identities.

A chat identity must survive:

* process restart;
* temporary disconnection;
* reconnect;
* synchronization.

A chat identity must not survive chat destruction unless explicitly exported for debugging in a development-only build.

```text
new chat
    → new identity

restart active chat
    → restore same identity

expired chat
    → delete identity
```

**Decision: Fixed**

## 5.2 Transport Identity

The transport identity authenticates the network connection.

It is used to:

* derive or represent the expected peer identity at the transport layer;
* reject connections from an unexpected peer after chat binding;
* prevent silent substitution of the transport endpoint.

**Decision: Fixed**

The exact transport key type depends on the selected P2P framework.

**Decision: Open**

## 5.3 Message-Signing Identity

The message-signing identity signs durable application-layer records.

It is separate from:

* the transport encryption key;
* message-encryption keys;
* the local storage key;
* the vault-unlock key.

The signing identity authenticates records independently of the connection on which they are later synchronized.

**Decision: Fixed**

## 5.4 Identity Bundle

The protocol requires a cryptographic binding between:

* the transport identity;
* the message-signing public key;
* the chat identifier;
* the protocol version.

Conceptually:

```text
IdentityBundle {
    protocol_version
    chat_id
    transport_identity
    signing_public_key
    binding_signature
}
```

The exact signing direction and canonical encoding remain open until the handshake is specified.

**Decision: Provisional**

## 5.5 Alias and Fingerprint

A short alias is derived for display purposes.

```text
0xVd31A7
```

A longer fingerprint is displayed for manual verification.

```text
7A91 C213 37DE 6B10
```

Aliases must not be used as unique protocol identifiers.

Fingerprints must be derived from the complete identity context, not from an arbitrary display name.

**Decision: Fixed**

The exact fingerprint encoding remains open.

---

# 6. Key Hierarchy

Rolla-Node separates key roles.

```text
User passphrase
    ↓ memory-hard KDF
Vault Unlock Key
    ↓ decrypts
Encrypted Key Vault
    ├── local storage key
    ├── per-chat transport private key
    ├── per-chat signing private key
    ├── chat master secret
    └── temporary invitation secrets
```

The `Chat Master Secret` derives purpose-specific subkeys.

```text
Chat Master Secret
    ├── Alice → Bob message key
    ├── Bob → Alice message key
    ├── key-confirmation material
    └── future protocol-specific subkeys
```

Key derivation contexts must include sufficient domain separation, such as:

```text
protocol identifier
protocol version
chat identifier
participant identities
key purpose
message direction
```

## 6.1 Vault Unlock Key

Derived from:

* user passphrase;
* random salt;
* memory-hard KDF parameters.

It is used only to protect the local vault.

It must not be used directly for:

* message encryption;
* message signatures;
* transport identity;
* record hashing;
* local storage record encryption.

**Decision: Fixed**

## 6.2 Local Storage Key

A randomly generated key stored inside the encrypted vault.

It protects local storage envelopes.

It is local to one installation and is not shared with the peer.

**Decision: Fixed**

## 6.3 Chat Master Secret

A random per-chat secret shared by both participants after peer binding and verification.

It is used to derive direction-specific application-layer encryption keys.

The initial architecture does not provide a ratchet or post-compromise security.

**Decision: Provisional**

The exact establishment and key-confirmation procedure must be fixed before application-layer encryption is implemented.

**Decision: Open**

## 6.4 Direction-Specific Message Keys

Alice and Bob use logically separate directions:

```text
Alice → Bob
Bob → Alice
```

Using separate directional keys reduces accidental nonce and context reuse across authors.

**Decision: Provisional**

## 6.5 Key Deletion

After chat destruction, the official node deletes:

* the chat master secret;
* derived message keys;
* transport private identity;
* signing private identity;
* invitation secrets;
* local storage records for the chat.

Best-effort memory zeroization may be applied, but Rolla-Node does not claim guaranteed removal from:

* swap;
* hibernation images;
* crash dumps;
* operating-system caches;
* backups;
* SSD wear-leveling copies.

---

# 7. Main Protocol Objects

The following objects are conceptual. Their exact Rust definitions and encoding are not fixed here.

## 7.1 Invitation

```text
Invite {
    protocol_version
    chat_id
    inviter_identity_bundle
    peer_addresses
    one_time_join_token
    proposed_chat_ttl
    invite_expires_at
    signature
}
```

Purpose:

* identify the expected inviter;
* locate the inviter node;
* limit who can begin the join procedure;
* bind the proposed chat context;
* prevent silent modification.

## 7.2 Chat Agreement

```text
ChatAgreement {
    protocol_version
    chat_id
    participant_a_identity
    participant_b_identity
    activated_at
    ttl
    expires_at
    participant_a_signature
    participant_b_signature
}
```

Purpose:

* bind both identities to the same chat;
* bind both participants to the same expiration;
* provide a stable lifecycle agreement;
* prevent one peer from silently changing TTL or membership.

**Decision: Provisional**

The exact activation transcript remains open.

## 7.3 Message Record

```text
MessageRecord {
    protocol_version
    chat_id
    author_identity
    author_sequence
    previous_author_hash
    observed_peer_hash
    lamport_clock
    nonce
    ciphertext
    signature
}
```

Purpose:

* transport one encrypted message;
* authenticate its author;
* link it into the author's chain;
* link it to the latest peer state observed by the author;
* support deterministic merge;
* support reconnect synchronization.

Detailed invariants belong in [`BRAIDED_LOG.md`](BRAIDED_LOG.md).

## 7.4 Stored Envelope

```text
StoredEnvelope {
    storage_version
    local_nonce
    encrypted_record
    authentication_tag
}
```

Purpose:

* protect the complete portable message record on local storage;
* conceal sensitive record metadata from a filesystem attacker;
* detect local record corruption.

The exact storage-envelope format remains open.

## 7.5 Remote Checkpoint

```text
RemoteCheckpoint {
    remote_author_identity
    latest_accepted_sequence
    latest_accepted_head_hash
    latest_accepted_lamport_clock
}
```

Purpose:

* remember previously accepted remote history without permanently retaining peer plaintext;
* detect rollback;
* detect same-author conflicting history;
* validate reconnect synchronization.

## 7.6 Synchronization Summary

```text
SyncSummary {
    local_log_head
    last_accepted_remote_checkpoint
    available_remote_cache_range
}
```

Purpose:

* describe what the node owns;
* describe what remote state it previously accepted;
* determine which records must be transferred.

The exact synchronization request model remains open until the Braided Message Log semantics are finalized.

---

# 8. Chat Lifecycle

## 8.1 Lifecycle States

The initial chat state machine is:

```text
Created
    ↓
AwaitingPeer
    ↓
AwaitingVerification
    ↓
Establishing
    ↓
Active
    ↕
Disconnected
    ↓
Expired
    ↓
Destroyed
```

A joiner may enter through:

```text
InviteLoaded
    ↓
Connecting
    ↓
AwaitingVerification
    ↓
Establishing
    ↓
Active
```

## 8.2 State Meaning

### `Created`

Local identities, chat identifier, invitation token, and proposed TTL have been generated.

No remote peer is bound.

### `AwaitingPeer`

The creator is listening for an incoming join attempt.

### `InviteLoaded`

The joiner has decoded and locally validated an invitation.

No network connection has yet been accepted.

### `Connecting`

The joiner is dialing the expected inviter transport identity.

### `AwaitingVerification`

A candidate peer identity has been authenticated at the transport layer but has not yet been approved for the chat.

No application-layer chat secret should be shared at this stage.

### `Establishing`

Both peer identities have been accepted.

The nodes are establishing the chat agreement, confirming keys, and agreeing on expiration.

### `Active`

Messages may be created, sent, received, validated, displayed, stored, and synchronized.

### `Disconnected`

The remote peer is unavailable, but the chat has not expired.

The local user may continue creating local messages.

### `Expired`

The current time is at or beyond the chat expiration.

No new messages or synchronization operations are accepted.

Cleanup is required.

### `Destroyed`

Local records, identities, and chat secrets have been removed.

The chat cannot be restored through normal protocol operation.

## 8.3 Invalid Transitions

Examples of invalid operations:

```text
send message while AwaitingVerification
synchronize before chat establishment
accept a third peer after peer binding
change chat TTL after activation
reopen a Destroyed chat
accept messages after expiration
reuse a consumed invitation token
```

Invalid transitions must produce typed errors.

**Decision: Fixed**

## 8.4 One-Session Mutual Close

Automatic destruction when both users leave is not part of the initial lifecycle.

A future one-session mode may use signed close intents and a fallback TTL.

It is documented in [`NOT_NOW.md`](NOT_NOW.md).

---

# 9. Invitation and Peer-Binding Flow

## 9.1 Creator Flow

```text
1. User creates a chat.
2. Node generates:
   - chat identifier;
   - transport identity;
   - message-signing identity;
   - one-time join token;
   - proposed TTL.
3. Node begins listening.
4. Node creates and signs an invitation.
5. User transfers the invitation through an external channel.
```

## 9.2 Joiner Flow

```text
1. User supplies the invitation.
2. Node decodes it under strict size limits.
3. Node verifies:
   - protocol version;
   - invitation signature;
   - invitation expiration;
   - supported TTL;
   - structural validity.
4. Node generates its own per-chat identities.
5. Node dials the expected inviter identity.
6. Node presents:
   - join token;
   - identity bundle;
   - chat identifier.
```

## 9.3 Peer Approval

The creator displays the joiner's fingerprint.

The joiner displays the creator's fingerprint derived from the invitation and authenticated connection.

Both users should be able to compare fingerprints through an independent channel.

The creator explicitly approves or rejects the candidate peer.

After approval:

```text
expected_peer = approved_peer_identity
join_token = consumed
```

Later connections from any other peer identity are rejected.

**Decision: Fixed**

## 9.4 Chat Establishment

After peer approval:

```text
1. Both nodes bind participant identities to the chat.
2. Both nodes agree on activation and expiration.
3. A chat master secret is established.
4. Direction-specific message keys are derived.
5. Key confirmation is performed.
6. Both nodes enter Active state.
```

No application-layer secret should be transferred before the intended peer identity has been approved.

**Decision: Fixed**

The exact cryptographic transcript remains open.

---

# 10. Outgoing Message Flow

When the local user enters a message:

```text
Terminal input
    ↓
Node command
    ↓
Validate plaintext size
    ↓
Read local author state
    ↓
Create message header
    ↓
Encrypt plaintext
    ↓
Sign complete record
    ↓
Update local Braided Message Log
    ↓
Encrypt local storage envelope
    ↓
Persist local record
    ↓
Send portable record if peer is connected
    ↓
Display accepted local message
```

## 10.1 Header Creation

The runtime obtains:

* next local author sequence;
* previous local author hash;
* latest accepted remote hash, if available;
* next valid Lamport clock;
* current chat identifier;
* current protocol version.

## 10.2 Encryption

The plaintext is encrypted using the local-to-remote direction key and a unique nonce.

The non-encrypted protocol header is authenticated as associated data or included in the signed canonical payload.

## 10.3 Signature

The node signs the canonical message representation.

The signature must bind at least:

* protocol version;
* chat identifier;
* author identity;
* author sequence;
* parent hashes;
* Lamport clock;
* nonce;
* ciphertext.

## 10.4 Local Acceptance

A locally authored message is not considered committed until:

* encryption succeeds;
* signing succeeds;
* local chain validation succeeds;
* durable storage succeeds.

Whether the record may be displayed before durable storage completes is an implementation decision that must be explicit.

**Decision: Open**

## 10.5 Offline Creation

If the peer is disconnected:

* the record is persisted locally;
* the local author log advances;
* the message is displayed locally;
* delivery remains pending;
* the original portable encrypted record is sent after reconnect.

Offline records are not re-created or re-signed during synchronization.

**Decision: Fixed**

---

# 11. Incoming Message Flow

When a record arrives from the network:

```text
Network frame
    ↓
Frame-size validation
    ↓
Decode bounded protocol object
    ↓
Protocol-version validation
    ↓
Chat and peer validation
    ↓
Signature verification
    ↓
Sequence and chain validation
    ↓
Lamport validation
    ↓
Replay / duplicate / equivocation checks
    ↓
AEAD decryption
    ↓
Braided Message Log update
    ↓
Remote checkpoint update
    ↓
Display plaintext
```

## 11.1 Validation Order

Cheap structural checks should occur before expensive cryptographic operations.

A preferred validation order is:

```text
1. encoded frame size
2. object type
3. protocol version
4. chat identifier
5. expected author identity
6. field bounds
7. expiration
8. signature
9. chain and sequence
10. replay and conflict state
11. ciphertext authentication
12. state mutation
```

The exact order may be adjusted to avoid side channels or duplicate work, but invalid input must not mutate accepted state.

**Decision: Fixed**

## 11.2 Remote Persistence

Peer-authored message records are not permanently stored by default.

While the process is running, validated peer records may be held in memory to reconstruct and display the complete chat.

The node persists only a compact remote checkpoint required to detect later rollback or conflicting history.

**Decision: Fixed**

## 11.3 Duplicate Handling

An exact previously accepted record should be handled idempotently.

A different record from the same author using the same sequence number must be treated as a conflict.

Detailed rules belong in [`BRAIDED_LOG.md`](BRAIDED_LOG.md).

---

# 12. Local Storage Architecture

## 12.1 Two Encryption Layers

Rolla-Node uses two conceptual encryption layers.

```text
Plaintext message
    ↓ application-layer message encryption
Portable MessageRecord
    ↓ local storage encryption
StoredEnvelope
    ↓
Local database or files
```

## 12.2 Portable Message Record

The inner `MessageRecord` is:

* encrypted for the chat participants;
* signed by its author;
* independent of one transport session;
* reusable during reconnect synchronization;
* part of the Braided Message Log.

## 12.3 Local Stored Envelope

The outer `StoredEnvelope` is:

* encrypted using the local storage key;
* specific to one local installation;
* not sent to the peer;
* intended to hide the full record and sensitive metadata from offline storage inspection.

## 12.4 Persisted Data

The local node persists:

* encrypted vault;
* local encrypted author records;
* local author head;
* local sequence;
* local Lamport state;
* last accepted remote checkpoint;
* chat agreement;
* expiration state;
* consumed invitation state;
* required synchronization metadata.

The local node does not intentionally persist:

* plaintext messages;
* peer plaintext;
* complete peer message history;
* vault passphrase;
* derived vault-unlock key after shutdown.

## 12.5 Storage Corruption

Authenticated decryption failure or invalid local chain state must not be silently ignored.

Possible outcomes include:

* mark one record as corrupted;
* refuse to restore the chat;
* allow explicit destruction;
* produce a diagnostic error without plaintext or keys.

The exact recovery policy remains open until the storage schema is selected.

**Decision: Open**

## 12.6 Atomicity

Updates that must remain consistent include:

```text
local encrypted record
local sequence
local log head
Lamport clock
```

The storage layer should commit them atomically or use a recoverable journaled procedure.

**Decision: Fixed requirement**

The implementation mechanism remains open.

---

# 13. Restart and Recovery

When a node restarts:

```text
1. Request passphrase in the terminal.
2. Derive the vault-unlock key.
3. Decrypt and authenticate the vault.
4. Load the active chat metadata.
5. Check expiration before restoring Active state.
6. Decrypt local stored envelopes.
7. Reconstruct and validate the local author log.
8. Restore:
   - local sequence;
   - local head hash;
   - Lamport state;
   - remote checkpoint;
   - participant identities.
9. Start networking.
10. Attempt or await peer reconnect.
```

## 13.1 State Available Before Peer Reconnect

After restart, the node can recover:

* its own messages;
* its own author chain;
* the last accepted remote checkpoint;
* cross-links stored inside its own records;
* chat identities and keys;
* expiration state.

It cannot reconstruct the complete peer-authored history until the peer reconnects and provides its author log.

The interface should clearly distinguish:

```text
local author history restored
remote history unavailable
waiting for peer synchronization
```

## 13.2 Startup Expiration

If the chat expired while the process was not running:

```text
load vault
    ↓
detect expiration
    ↓
do not enter Active state
    ↓
delete chat records and keys
    ↓
enter Destroyed state
```

The node must not briefly restore or expose an expired chat as active.

**Decision: Fixed**

---

# 14. Reconnect Synchronization

## 14.1 Synchronization Principle

Each participant is authoritative only for that participant's own author log.

```text
Alice transfers Alice records.
Bob transfers Bob records.
```

A node must not create or modify peer-authored records.

## 14.2 Same-Process Reconnect

If validated peer records remain available in memory, the node may request only the missing suffix.

Example:

```text
Alice has Bob records B1..B7 in memory.
Alice checkpoint = B7.
Bob reconnects with head B10.

Bob sends B8..B10.
```

## 14.3 Reconnect After Restart

After restart, peer records are no longer available locally.

The node may need the peer to resend its complete unexpired author log.

The persisted remote checkpoint is still used to verify that the resent history contains the previously accepted state.

Example:

```text
Alice persisted:
    Bob checkpoint = B7 / hash(B7)

Alice restarted:
    Bob messages absent

Bob reconnects:
    sends B1..B10

Alice verifies:
    valid author chain
    record B7 hash matches stored checkpoint
    B8..B10 extend the accepted history
```

This allows full chat reconstruction without permanently retaining peer history.

**Decision: Fixed**

## 14.4 Synchronization Validation

The receiver validates:

* expected author identity;
* supported protocol version;
* record-count limit;
* total batch-size limit;
* sequence continuity;
* author-chain continuity;
* checkpoint consistency;
* signatures;
* Lamport constraints;
* expiration;
* duplicate status;
* same-author conflicts;
* cross-links.

## 14.5 Synchronization Failure

A synchronization failure must not overwrite previously accepted state.

Possible errors include:

```text
remote rollback
remote equivocation
missing required prefix
invalid signature
invalid chain link
unsupported version
oversized batch
expired chat
unexpected author
```

The exact recovery behavior for each error will be specified in `BRAIDED_LOG.md` and `THREAT_MODEL.md`.

---

# 15. Expiration and Destruction

## 15.1 Expiration Source

The active chat agreement contains one expiration value accepted by both participants.

Individual messages do not independently extend the lifetime of the chat.

**Decision: Fixed**

## 15.2 Expiration Effects

After expiration:

* outgoing message creation is rejected;
* incoming message records are rejected;
* synchronization requests are rejected;
* invitation use is rejected;
* local message records are deleted;
* chat secrets are deleted;
* per-chat identities are deleted;
* unnecessary metadata is deleted;
* the chat becomes `Destroyed`.

## 15.3 Clock Behavior

Wall-clock time is required to enforce the TTL.

A malicious or incorrect local system clock may affect expiration behavior.

The initial implementation should avoid moving its effective observed time backwards within one active state.

Possible mitigation:

```text
effective_now = max(system_time, last_observed_time)
```

The exact clock-rollback policy remains open and must be documented in the threat model.

**Decision: Open**

## 15.4 Cryptographic Deletion

The security objective is to make remaining encrypted records unusable by removing the required keys.

Rolla-Node does not guarantee physical erasure of every storage copy.

---

# 16. Networking Architecture

## 16.1 Initial Connectivity Stages

Development proceeds through:

```text
1. transport abstraction and bounded frame interface;
2. two processes on one machine;
3. host and virtual machine;
4. two devices on one LAN;
5. future web-like TLS/WebSocket transport;
6. direct connection across separate networks;
7. optional static relay;
8. later NAT-traversal improvements.
```

## 16.2 Transport Abstraction

The node and protocol layers must not depend directly on a concrete transport such as TCP, QUIC, libp2p, or WebSocket.

The transport boundary carries bounded application frames and reports connection lifecycle events. Transport implementations may differ in handshake mechanics, addressing, and deployment requirements, but they must expose the same protocol-facing behavior.

**Decision: Fixed before Phase 1 implementation**

## 16.3 Initial Direct TCP Transport

The first direct transport uses TCP on localhost and local networks.

TCP is selected because it is simple to implement, easy to test with two local processes, and exposes core Rust networking concerns without requiring a full P2P framework at the start.

The TCP transport must still enforce:

* bounded frame sizes;
* connection lifecycle reporting;
* read and write error propagation;
* no panic on malformed or disconnected input;
* no dependency from protocol logic on TCP-specific APIs.

TCP does not provide confidentiality, peer-relationship privacy, traffic-analysis resistance, or protocol-fingerprint resistance.

**Decision: Fixed for Phase 1**

## 16.4 Direct Connection

For direct communication, the invitation contains:

* a reachable peer address;
* the expected transport identity.

A direct connection may require:

* public IPv4;
* reachable IPv6;
* port forwarding;
* a network that permits inbound connectivity.

## 16.5 Web-Like Transport

A future web-like transport may carry the same bounded application frames over TLS/WebSocket.

Its goal is protocol-fingerprint reduction: avoiding a single obvious custom plaintext protocol signature where practical. It does not hide that two network endpoints are communicating, and it does not provide full traffic-analysis resistance.

The exact TLS, certificate, and WebSocket authentication model remains open.

**Decision: Provisional**

## 16.6 Relay Connection

A future static relay may allow two nodes behind restrictive NAT to establish a relayed connection.

The relay:

* forwards encrypted traffic;
* does not possess chat encryption keys;
* does not store message history;
* may observe network metadata;
* may deny or interrupt service.

Relay support is not required for the first local networking milestone.

**Decision: Provisional for the first usable internet release**

## 16.7 Ports

The node should request operating-system-assigned ports by default where practical.

```text
port 0
```

This avoids hard-coded port conflicts.

Explicit port configuration may be added later.

**Decision: Provisional**

Random ports are an operational convenience and are not an anonymity mechanism.

---

# 17. Input Limits and Resource Controls

Exact values will be fixed before the relevant protocol milestone.

Required limits include:

```text
maximum invitation size
maximum encoded frame size
maximum plaintext message size
maximum ciphertext size
maximum synchronization batch size
maximum records per batch
maximum pending requests
maximum connected peers
maximum buffered out-of-order records
maximum command queue capacity
maximum storage queue capacity
request timeout
handshake timeout
retry limit
```

The initial node accepts exactly one chat peer.

Input length must be checked before allocating memory based on an untrusted length prefix.

**Decision: Fixed requirement**

Exact numbers are open.

---

# 18. Error Handling

## 18.1 Error Categories

Rolla-Node should distinguish:

### User Errors

Examples:

* invalid invitation string;
* incorrect passphrase;
* unsupported TTL;
* unavailable peer;
* expired chat.

### Protocol Errors

Examples:

* invalid signature;
* wrong chat identifier;
* replay;
* duplicate;
* rollback;
* equivocation;
* invalid sequence;
* invalid cross-link;
* unsupported protocol version.

### Storage Errors

Examples:

* corrupted encrypted envelope;
* failed atomic commit;
* unavailable filesystem;
* invalid vault.

### Internal Errors

Examples:

* broken invariant;
* impossible state transition;
* unexpected channel closure.

## 18.2 Untrusted Input

Malformed network or invitation input must return a typed error or close the offending connection.

It must not:

* panic;
* trigger unbounded retries;
* expose secrets;
* corrupt accepted state;
* produce uncontrolled allocations.

**Decision: Fixed**

## 18.3 Panics

A panic indicates an implementation defect, not a valid response to malicious input.

`unwrap` and `expect` must not be used on paths influenced by:

* network input;
* invitation input;
* filesystem contents;
* terminal input;
* peer state;
* system time conversion.

Limited use may be allowed in tests or for compile-time-known invariants.

**Decision: Fixed**

---

# 19. Logging and Diagnostics

Rolla-node uses structured diagnostics.

Logs may include:

* node lifecycle state;
* connection state;
* protocol error category;
* message sequence numbers;
* synchronization counts;
* storage operation status;
* expiration events.

Logs must not include:

* vault passphrase;
* vault-unlock key;
* private keys;
* chat master secret;
* derived message keys;
* local storage key;
* plaintext message content;
* complete invitation token;
* decrypted vault contents.

Peer identifiers and network addresses should be minimized or redacted in normal logs.

**Decision: Fixed**

A separate development mode may provide more diagnostics, but it must still avoid logging secrets and plaintext.

---

# 20. Export Architecture

The official client allows the user to export only locally authored messages.

Export flow:

```text
explicit user request
    ↓
filter local author records
    ↓
decrypt own message payloads
    ↓
format plaintext lines
    ↓
write user-selected text file
```

The export excludes:

* peer-authored messages;
* timestamps;
* chat identifier;
* full public keys;
* network metadata;
* system events.

Once exported, the plaintext file is outside Rolla-Node's encrypted-storage guarantees.

**Decision: Fixed**

---

# 21. Graceful Shutdown

Shutdown should:

```text
1. stop accepting new user commands;
2. stop starting new protocol operations;
3. finish or cancel bounded in-flight work;
4. persist required local state;
5. close peer connections;
6. clear sensitive in-memory state where practical;
7. stop storage and networking components;
8. exit the process.
```

Closing the terminal or receiving an operating-system signal must not intentionally leave partially committed state.

Crash consistency depends on the selected storage engine and must be tested separately.

**Decision: Fixed requirement**

---

# 22. Initial Repository Structure

The project should begin with a small workspace.

```text
rolla-node/
├── Cargo.toml
├── README.md
├── ARCHITECTURE.md
├── BRAIDED_LOG.md
├── THREAT_MODEL.md
├── ROADMAP.md
├── NOT_NOW.md
├── AGENTS.md
└── crates/
    ├── rolla-protocol/
    └── rolla-node/
```

## 22.1 `rolla-protocol`

Expected responsibilities:

* protocol types;
* versioning;
* invitation objects;
* identity-binding objects;
* message-record definitions;
* synchronization objects;
* validation errors;
* canonical encoding interfaces.

It should not depend on:

* terminal UI;
* concrete database implementation;
* browser API;
* operating-system-specific code.

## 22.2 `rolla-node`

Expected responsibilities:

* executable entry point;
* terminal commands;
* runtime state;
* networking;
* cryptographic operations;
* Braided Message Log state;
* persistence;
* expiration;
* synchronization;
* export.

Internal modules may initially remain inside this crate.

Potential future crates should be extracted only after stable boundaries appear in working code.

**Decision: Fixed**

Do not create many empty crates in advance.

---

# 23. Architecture Invariants

The implementation must preserve the following invariants.

## Identity

1. Every chat uses a fresh per-chat identity.
2. A bound chat accepts only its approved peer identity.
3. Aliases are never used as protocol identities.
4. Transport and message-signing identities are cryptographically bound.

## Keys

5. The user passphrase is never used directly as a chat key.
6. Keys for unrelated purposes are separated.
7. The local storage key is never shared with the peer.
8. Private keys are not exposed to the browser UI.
9. Chat keys are deleted after chat destruction.

## Messages

10. Every accepted record belongs to the active chat.
11. Every accepted record is authored by one of the two bound participants.
12. Every accepted record passes signature validation.
13. Every accepted ciphertext passes authentication.
14. Every author sequence is monotonic.
15. Same-author conflicting records are not silently accepted.
16. Invalid records do not mutate accepted log state.

## Storage

17. Plaintext message history is not intentionally stored on disk.
18. Local author records are stored inside authenticated encrypted envelopes.
19. Peer-authored history is not permanently stored by default.
20. State updates preserve local record, sequence, head, and clock consistency.
21. Corrupted storage is not silently treated as valid.

## Runtime

22. One node process manages one active chat in the initial release.
23. Network-controlled queues and allocations are bounded.
24. Malformed external input must not cause a panic.
25. Expired chats cannot send, receive, or synchronize records.
26. Destroyed chats cannot be restored without external backups or modified software.

---

# 24. Current Decision Register

## Fixed

* two-party chats;
* one active chat per process;
* per-chat identities;
* separate transport and message-signing identities;
* authenticated encrypted transport;
* transport abstraction between protocol and concrete networking;
* application-layer encrypted and signed records;
* Braided Message Log;
* cross-links plus Lamport clock;
* offline local message creation;
* permanent storage of only the local author log;
* persisted remote checkpoint;
* passphrase-protected vault;
* separate local storage encryption;
* fixed chat TTL;
* terminal-first interface;
* browser cryptography prohibited;
* bounded processing;
* explicit lifecycle state machine;
* no custom cryptographic primitives;
* no panic on untrusted input.

## Provisional

* actor-like `NodeRuntime`;
* dedicated storage worker;
* initial direct transport implementation;
* future web-like TLS/WebSocket transport;
* per-direction message keys;
* creator-generated chat master secret;
* identity-bundle format;
* signed chat agreement;
* operating-system-assigned ports;
* static relay for the first general internet release;
* exact initial workspace boundaries.

## Open

* exact networking library and transport configuration;
* exact transport trait/API shape;
* TLS/WebSocket authentication and certificate model;
* exact signature algorithm;
* exact AEAD algorithm;
* exact KDF parameters;
* exact subkey-derivation mechanism;
* canonical binary encoding;
* chat-establishment transcript;
* key-confirmation mechanism;
* storage engine;
* storage schema;
* crash-recovery policy;
* exact protocol limits;
* clock-rollback handling;
* browser API authentication;
* browser UI framework;
* relay deployment;
* direct-connect fallback behavior;
* durable-storage-before-display behavior.

---

# 25. Related Documents

* [`README.md`](README.md) — public project vision;
* [`BRAIDED_LOG.md`](BRAIDED_LOG.md) — author chains, cross-links, Lamport ordering, synchronization, and conflicts;
* [`THREAT_MODEL.md`](THREAT_MODEL.md) — assets, adversaries, assumptions, threats, and residual risks;
* [`ROADMAP.md`](ROADMAP.md) — implementation order and acceptance criteria;
* [`NOT_NOW.md`](NOT_NOW.md) — deliberately deferred features;
* [`AGENTS.md`](AGENTS.md) — coding-agent rules and scope constraints.

## Architecture Review Rule

Changes to any fixed decision or architecture invariant require:

1. a written explanation of the motivation;
2. identified security and compatibility consequences;
3. updates to affected documentation;
4. updates to relevant tests;
5. explicit approval before implementation.
