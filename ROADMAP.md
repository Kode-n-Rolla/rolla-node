# rolla-node Roadmap

## Goal

Build a working two-party ephemeral P2P messenger through small, testable milestones.

Each milestone must:

* produce a runnable result;
* preserve all completed behavior;
* include tests for its security invariants;
* avoid features assigned to later milestones;
* update affected documentation.

Only the current milestone is in active scope.

## Progress Snapshot

Current active milestone: Phase 1.

Implemented:

* Cargo workspace with `rolla-node` and `rolla-protocol`;
* CLI parsing for help, version, `listen`, and `dial <address>`;
* protocol version type and current protocol version;
* bounded frame type with frame-kind validation;
* deterministic frame header encoding and decoding;
* negative frame tests for malformed, oversized, unsupported-version, and unknown-kind input;
* early TCP helpers for listener binding and frame decoding.

Not complete yet:

* protocol-facing transport abstraction;
* actual `listen` and `dial` runtime behavior;
* bounded transport sessions;
* peer identity exchange and unexpected-peer rejection;
* connection and disconnection events;
* clean `clippy -D warnings` run.

---

# Phase 0 — Project Foundation

## Goal

Create the repository and establish implementation rules.

## Tasks

* create the Rust workspace;
* create `rolla-protocol`;
* create `rolla-node`;
* add formatting, linting, and test commands;
* add structured logging;
* add typed top-level errors;
* commit project documentation;
* select the initial Rust edition and minimum supported Rust version.

## Acceptance Criteria

* `cargo build --workspace` succeeds;
* `cargo test --workspace` succeeds;
* `cargo fmt --check` succeeds;
* `cargo clippy --workspace --all-targets -- -D warnings` succeeds;
* the binary prints a version and help message;
* agent instructions are documented locally without relying on chat history.

## Implementation Status

Mostly complete.

Done:

* workspace root exists;
* `rolla-node` crate exists;
* `rolla-protocol` crate exists;
* workspace edition and version are defined;
* help and version CLI paths are implemented and tested;
* project documentation exists.

Remaining before Phase 0 can be considered fully closed:

* decide which documentation files are public and which remain local-only;
* ensure all required checks pass without warnings.

## Excluded

* networking;
* cryptography;
* storage;
* chat behavior.

---

# Phase 1 — Transport Abstraction and Two Local Nodes

## Goal

Connect two `rolla-node` processes through a transport abstraction and exchange bounded protocol messages.

## Tasks

* define the protocol-facing transport abstraction;
* keep application and protocol logic independent from concrete transport details;
* implement the initial direct local/LAN transport using TCP;
* generate temporary transport identities;
* listen on an operating-system-assigned port;
* dial a known peer address;
* establish bounded transport sessions;
* define the first protocol version;
* implement bounded request and response frames shared by all transports;
* report connection and disconnection events.

## Implementation Status

In progress.

Done:

* first protocol version is defined;
* bounded frame header layout is defined;
* frame kind conversion is validated;
* frame construction rejects oversized payloads;
* frame decoding rejects malformed headers, oversized payload lengths, unsupported versions, unknown frame kinds, and truncated payloads;
* frame encoding and decode round trip are tested;
* CLI accepts `listen` and `dial <address>`;
* initial TCP error conversion, listener binding, and protocol-frame decode helper exist.

Next:

* introduce the protocol-facing transport boundary;
* connect CLI `listen` to TCP listener behavior;
* connect CLI `dial <address>` to TCP dialing behavior;
* exchange one bounded test frame between two local nodes;
* add temporary peer identity exchange;
* reject an unexpected peer identity;
* report connection and disconnection events;
* remove or resolve warnings before treating the phase as complete.

## Acceptance Criteria

```text
Alice starts a node.
Bob starts a node.
Bob connects to Alice.
Both nodes display the authenticated peer identity.
Alice sends a bounded test message.
Bob receives it.
An unexpected peer identity is rejected.
The node and protocol layers do not depend directly on a concrete transport implementation.
```

## Security Tests

* malformed frame;
* oversized frame;
* unsupported protocol version;
* unexpected peer identity;
* handshake timeout;
* unexpected disconnect;
* no panic on invalid network input.

## Excluded

* invitations;
* persistent identities;
* message encryption at the application layer;
* Braided Message Log;
* storage;
* TLS/WebSocket transport;
* relay transport;
* traffic padding;
* cover traffic;
* censorship resistance;
* network anonymity.

## Privacy Guarantees

Phase 1 establishes transport independence and bounded frame handling over a simple TCP direct transport. TCP is selected for implementation simplicity, predictable behavior, and easy local/LAN debugging. Phase 1 does not provide transport confidentiality, application-layer message encryption, IP-address hiding, port hiding, timing protection, packet-size hiding, traffic-volume hiding, protocol indistinguishability, or peer-relationship privacy.

A web-like TLS/WebSocket transport is planned as a later small milestone after the transport boundary is implemented.

---

# Phase 1A — Web-Like Transport

## Goal

Carry the same bounded application frames over a TLS/WebSocket-based transport.

## Tasks

* implement a transport using TLS/WebSocket;
* preserve the existing protocol-facing transport abstraction;
* keep rolla peer authentication in the rolla protocol layer;
* document TLS and certificate assumptions;
* test malformed and oversized frames over the web-like transport;
* compare behavior with the initial direct transport.

## Acceptance Criteria

```text
Alice and Bob run rolla-node using the web-like transport.
They exchange the same bounded protocol messages used by the direct transport.
The protocol layer does not know which concrete transport carried the frames.
Malformed and oversized frames are rejected.
```

## Excluded

* browser UI;
* relay infrastructure;
* Tor;
* traffic padding;
* cover traffic;
* censorship resistance;
* indistinguishability from ordinary browser traffic.

---

# Phase 2 — Per-Chat Identity and Invitation

## Goal

Create a chat through a signed one-time invitation and bind exactly one peer.

## Tasks

* create `ChatId`;
* create per-chat transport and signing identities;
* define `IdentityBundle`;
* cryptographically bind the transport identity to the signing identity;
* define and sign `Invite`;
* encode and decode invitation strings;
* add invitation expiration;
* add a one-time join token;
* display aliases and fingerprints;
* require explicit peer approval;
* persist no secrets yet.

## Acceptance Criteria

```text
Alice creates a chat.
Alice receives an encoded invitation.
Bob loads and verifies the invitation.
Bob connects to the expected Alice identity.
Both nodes display fingerprints.
Alice approves Bob.
The invitation becomes consumed.
Any other peer is rejected.
```

## Security Tests

* invalid invite signature;
* modified invite fields;
* expired invite;
* oversized invite;
* reused join token;
* wrong chat ID;
* wrong transport identity;
* unapproved peer.

## Excluded

* message history;
* application-layer encryption;
* reconnect after process restart;
* storage.

---

# Phase 3 — Encrypted Signed Messages

## Goal

Exchange authenticated application-layer message records through the terminal.

## Tasks

* define the canonical `MessageRecord` representation;
* select the signature algorithm;
* select AEAD encryption;
* establish the chat master secret;
* derive direction-specific message keys;
* confirm both peers derived compatible keys;
* encrypt message plaintext;
* authenticate message metadata;
* sign complete records;
* implement interactive terminal input;
* enforce message and ciphertext size limits.

## Acceptance Criteria

```text
Alice and Bob establish a verified chat.
Alice types a message in the terminal.
Bob receives and decrypts it.
Bob replies.
Alice receives and decrypts the reply.
Modified ciphertext is rejected.
A forged author signature is rejected.
```

## Security Tests

* altered ciphertext;
* altered authenticated header;
* invalid signature;
* wrong chat ID;
* wrong author;
* reused nonce test where applicable;
* oversized plaintext;
* key-confirmation failure;
* no plaintext in logs.

## Excluded

* persistent storage;
* offline writing;
* reconnect synchronization;
* complete Braided Message Log.

---

# Phase 4 — Braided Message Log

## Goal

Implement the core conversation model.

## Tasks

* add independent author sequence numbers;
* add `previous_author_hash`;
* add `observed_peer_hash`;
* add Lamport clocks;
* calculate canonical record hashes;
* maintain local and remote in-memory author logs;
* detect exact duplicates;
* detect sequence gaps;
* detect invalid author links;
* detect invalid peer observation links;
* detect same-author equivocation;
* produce deterministic display order.

## Acceptance Criteria

```text
Alice and Bob exchange cross-linked records.
Both nodes reconstruct the same message order.
Each author's chain validates independently.
Concurrent records from different authors are accepted.
Conflicting records from the same author are rejected.
```

## Security Tests

* valid sequential author chain;
* valid cross-links;
* duplicate delivery;
* sequence gap;
* invalid previous-author hash;
* invalid observed-peer hash;
* invalid Lamport progression;
* same-author equivocation;
* deterministic merge of concurrent messages.

## Excluded

* disk persistence;
* restart recovery;
* network synchronization after restart.

---

# Phase 5 — Offline Writing and In-Memory Reconnect

## Goal

Allow both participants to write while disconnected and synchronize after reconnect.

## Tasks

* preserve active chat state after transport disconnect;
* allow local message creation while disconnected;
* mark records as pending delivery;
* exchange log summaries after reconnect;
* request missing suffixes;
* transfer original encrypted signed records;
* enforce synchronization batch limits;
* update in-memory remote checkpoints.

## Acceptance Criteria

```text
Alice and Bob exchange messages.
The connection is interrupted.
Alice writes multiple messages.
Bob independently writes multiple messages.
The connection is restored.
Both nodes synchronize missing records.
Both nodes display the same merged conversation.
```

## Security Tests

* repeated reconnect;
* duplicate synchronization batch;
* missing suffix;
* invalid synchronization author;
* oversized batch;
* partial batch;
* peer disconnect during synchronization;
* conflicting record during synchronization.

## Excluded

* process restart;
* encrypted disk storage;
* TTL cleanup.

---

# Phase 6 — Passphrase Vault and Encrypted Storage

## Goal

Persist active chat state without storing plaintext.

## Tasks

* select the storage engine;
* define the storage schema;
* derive a vault-unlock key from a passphrase;
* create an authenticated encrypted key vault;
* generate a random local storage key;
* implement encrypted `StoredEnvelope`;
* persist local author records;
* persist local sequence and Lamport state;
* persist chat identities and secrets;
* persist the latest accepted remote checkpoint;
* implement atomic local state updates;
* restore state after restart.

## Acceptance Criteria

```text
Alice creates and sends messages.
Alice stops the node.
Alice restarts the node and enters the passphrase.
Her identity, local messages, sequence, clock, and checkpoint are restored.
No message plaintext or private key is visible in storage files.
An incorrect password does not unlock the vault.
```

## Security Tests

* incorrect passphrase;
* modified vault;
* modified stored envelope;
* corrupted local author chain;
* interrupted storage update;
* restart after partial failure;
* plaintext search across storage files;
* secret-redaction in logs.

## Excluded

* full peer-history persistence;
* OS keychain;
* browser UI.

---

# Phase 7 — Restart Reconnect Synchronization

## Goal

Restore the complete conversation after one or both nodes restart.

## Tasks

* load the local author log after restart;
* load the persisted remote checkpoint;
* exchange synchronization summaries;
* resend complete unexpired author logs when required;
* prove that resent history contains the accepted checkpoint;
* detect rollback;
* detect replacement history;
* reconstruct peer history in memory;
* preserve local-only permanent storage.

## Acceptance Criteria

```text
Alice and Bob exchange messages.
Both nodes stop.
Both nodes restart.
Each node restores only its own permanent author log.
They reconnect.
Each peer resends its author log.
Stored checkpoints are verified.
The full conversation is reconstructed identically.
```

## Security Tests

* resent history containing the valid checkpoint;
* history shorter than the checkpoint;
* changed record at checkpoint sequence;
* unrelated replacement chain;
* missing prefix;
* valid extension after checkpoint;
* peer loses its local log;
* both peers lose required records.

---

# Phase 8 — Chat Lifetime and Destruction

## Goal

Enforce 6-, 12-, and 24-hour chat lifetimes.

## Tasks

* define and sign the chat agreement;
* establish one shared `expires_at`;
* validate TTL during startup;
* prevent effective time from moving backwards where practical;
* reject messages after expiration;
* reject synchronization after expiration;
* delete local encrypted records;
* delete per-chat identities and secrets;
* clear sensitive in-memory state where practical;
* mark the chat as destroyed.

## Acceptance Criteria

```text
Alice creates a chat with a supported TTL.
Both peers agree on the same expiration.
The chat remains usable before expiry.
After expiry, sending and synchronization fail.
Local records and chat secrets are removed.
A node restarted after expiry does not restore the chat.
```

## Security Tests

* unsupported TTL;
* conflicting peer expiration;
* message received after expiry;
* synchronization after expiry;
* process offline during expiry;
* local clock moves backwards;
* incomplete cleanup;
* attempt to reopen a destroyed chat.

---

# Phase 9 — Export and Terminal Usability

## Goal

Deliver a usable terminal-based `v0.1.0` candidate.

## Tasks

* finalize `create` and `join` commands;
* improve terminal message rendering;
* show connection and synchronization status;
* show remaining chat lifetime;
* implement graceful shutdown;
* export only locally authored messages;
* exclude timestamps, IDs, keys, peer messages, and network metadata;
* add clear errors and recovery instructions.

## Acceptance Criteria

```text
rolla-node create --ttl 12h
rolla-node join <invite>
rolla-node export-mine <output-path>
```

A user can:

* create a chat;
* verify a peer;
* exchange messages;
* write while disconnected;
* reconnect;
* restart both nodes;
* reconstruct the chat;
* export only their own messages;
* observe automatic expiration.

## Security Tests

* peer message excluded from export;
* export requires explicit action;
* exported file contains only the documented format;
* graceful shutdown preserves valid state;
* terminal input does not echo the passphrase;
* sensitive values do not appear in errors.

---

# Phase 10 — Hardening and `v0.1.0`

## Goal

Stabilize the terminal protocol release.

## Tasks

* fix all protocol size limits;
* fuzz invitation decoding;
* fuzz protocol decoding;
* fuzz message-record validation;
* test channel backpressure;
* test repeated invalid connections;
* test repeated reconnects;
* test storage corruption;
* run cross-platform builds;
* review dependency features;
* review secret handling;
* review all `unsafe` code;
* review all `unwrap` and `expect` calls;
* update all security documentation;
* produce a release security statement.

## Release Criteria

* all workspace tests pass;
* negative tests cover documented invariants;
* fuzz targets run without known crashes;
* no plaintext is intentionally stored or logged;
* one complete two-node scenario passes on two separate devices;
* Windows, Linux, and macOS builds succeed;
* known limitations are documented;
* no feature from `NOT_NOW.md` was added implicitly.

## `v0.1.0` Scope

`v0.1.0` is a terminal-based, two-party ephemeral chat supporting:

* verified per-chat identities;
* authenticated encrypted peer transport behind a transport abstraction;
* encrypted and signed message records;
* Braided Message Log;
* offline writing;
* reconnect and restart synchronization;
* encrypted passphrase-protected storage;
* fixed TTL;
* local-message export;
* bounded untrusted-input handling.

---

# Phase 11 — Real Internet Connectivity

## Goal

Allow two users on separate networks to communicate without requiring a shared LAN.

## Tasks

* validate direct public-address connections;
* document IPv4, IPv6, and port-forwarding behavior;
* add an optional static relay;
* preserve end-to-end application encryption through relay transport;
* add relay timeouts and resource limits;
* test relay interruption and fallback behavior.

## Acceptance Criteria

```text
Alice and Bob are on separate networks.
Both start rolla-node.
Bob joins through Alice's invitation.
The connection succeeds directly or through the configured relay.
The relay cannot decrypt message records.
```

## Excluded

* DHT;
* distributed discovery;
* automatic hole punching;
* Tor;
* metadata hiding;
* universal NAT traversal.

This phase may be moved before the final `v0.1.0` release if cross-network communication is required for the first public version.

---

# Phase 12 — Local Browser UI

## Goal

Add a user-friendly local interface without moving security-critical logic out of Rust.

## Tasks

* add a loopback-only HTTP/WebSocket API;
* authenticate each browser session;
* validate `Host` and `Origin`;
* serve all frontend assets locally;
* create chat and join flows;
* display fingerprint verification;
* display connection and sync state;
* display remaining TTL;
* send messages through the Rust node;
* export locally authored messages;
* open the browser from `rolla-node start`.

## Acceptance Criteria

```text
rolla-node start
```

The command:

* requests the passphrase in the terminal;
* unlocks the node;
* starts a loopback-only API;
* opens the local UI;
* keeps keys and cryptographic operations inside Rust.

## Security Tests

* remote interfaces are not bound;
* unauthorized WebSocket connection;
* invalid origin;
* invalid host;
* expired browser session;
* browser cannot request private keys;
* no remote frontend resources;
* no plaintext persistence in browser storage.

---

# Deferred Development

The following are not part of the active roadmap:

* multiple chats per process;
* group chats;
* attachments;
* mobile applications;
* OS keychain integration;
* mutual-close one-session chats;
* screenshot mitigation;
* duress passwords;
* decoy vaults;
* automatic NAT hole punching;
* Tor integration;
* traffic padding;
* key ratcheting;
* post-compromise security.

See [`NOT_NOW.md`](NOT_NOW.md).

---

# Milestone Completion Rule

A milestone is complete only when:

1. its acceptance scenario works;
2. its security tests pass;
3. affected documentation is updated;
4. no later milestone was implemented implicitly;
5. the result can be demonstrated without unfinished hidden dependencies.
