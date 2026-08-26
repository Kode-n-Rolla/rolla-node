# Threat Model

## Status

This document defines the security model for `rolla-node`: what the system protects, which attackers it considers, which guarantees it aims to provide, and which risks remain outside the initial design.

Security claims are limited to behavior that is implemented, tested, and documented by the current release. The project has not undergone an independent security audit.

## Current Security Position

The active milestone is Phase 1: Transport Abstraction and Two Local Nodes.

The current implementation provides:

* bounded protocol frame encoding and decoding;
* protocol version and frame-kind validation;
* CLI command parsing;
* early TCP transport scaffolding.

Phase 1 establishes transport independence and bounded frame handling for controlled local/LAN communication. It does not provide transport confidentiality, application-layer message encryption, network anonymity, peer-relationship privacy, traffic padding, cover traffic, censorship resistance, or indistinguishability from ordinary web browsing.

Later milestones add peer binding, invitations, application-layer encryption, signed message records, the Braided Message Log, encrypted local storage, reconnect synchronization, and expiration.

## Scope

This model covers:

* terminal interface;
* `rolla-node` process;
* transport abstraction and concrete peer transports;
* protocol frames;
* cryptographic identities and keys;
* invitation handling;
* application-layer encrypted messages;
* Braided Message Log;
* encrypted local storage;
* reconnect synchronization;
* chat expiration;
* future loopback-only browser API;
* future relay-compatible transports.

This model does not cover full security of the operating system, device firmware, internet routing infrastructure, external invitation channels, third-party backups, physical device access, or future mobile clients.

## Protected Assets

The primary assets are:

1. message plaintext;
2. chat master secrets and derived message keys;
3. transport and signing private keys;
4. local storage encryption keys;
5. vault passphrase and vault-unlock key;
6. integrity of local and remote message history;
7. peer identity and fingerprint binding;
8. invitation join capability;
9. chat expiration and destruction state;
10. availability of the local node;
11. network metadata, where practical.

Direct TCP transport exposes IP addresses, ports, connection timing, duration, packet sizes, traffic volume, and transport protocol to the network.

## Trust Boundaries

### Terminal to Node

The terminal is trusted to collect user input and display plaintext. Passphrases must be entered without terminal echo, must not be accepted as normal command-line arguments, and must never be logged.

### UI to Node

A future browser UI is less trusted than the Rust node. It may display plaintext, but it must not receive private keys, chat secrets, storage keys, decrypted vault contents, or authority to bypass protocol validation.

### Node to Network

All incoming network data is untrusted. Transport authentication does not make application protocol input safe or honest.

### Node to Peer

An approved peer may still behave maliciously. The protocol must distinguish third-party forgery from misbehavior by an approved peer.

An approved peer can retain displayed plaintext, modify its client, refuse synchronization, replay records, and sign conflicting data with its own key.

### Node to Filesystem

The filesystem is not trusted to preserve confidentiality or integrity. An attacker may copy, modify, delete, or roll back encrypted vault data, encrypted message records, metadata, temporary files, and backups.

### Node to Relay

Relays are not part of the initial direct transport. If relay-compatible transports are introduced later, a relay must not be trusted with plaintext or chat keys.

Adding relay support must not silently change any current no-central-server or no-third-party-infrastructure assumptions.

## Adversaries

### Passive Network Observer

Capabilities:

* captures network packets;
* observes IP addresses;
* observes ports;
* observes connection timing;
* observes connection duration;
* observes packet sizes;
* observes traffic volume;
* observes the transport protocol;
* cannot modify traffic.

Examples include an internet service provider, network administrator, or passive relay operator.

Rolla's initial goal against this adversary is content confidentiality once application-layer encryption is implemented. Protocol fingerprint reduction is a transport-design goal, but Phase 1 does not claim browser-like indistinguishability or traffic-analysis resistance.

### Active Network Attacker

Can intercept, modify, delay, drop, duplicate, and replay network traffic. Can attempt peer substitution, invitation replacement, and unexpected connections.

### Malicious Stranger

Can discover a node address, send malformed or oversized protocol input, attempt repeated handshakes, and try resource exhaustion. Does not possess an approved peer identity.

### Malicious Peer

Owns a valid chat identity and can create valid signatures for its own records. Can send conflicting history, replay records, refuse synchronization, send malformed but authenticated data, retain plaintext, and modify its own client.

### Offline Filesystem Attacker

Can copy and modify local storage, but does not know the passphrase and does not control the running process.

### Compromised Endpoint Attacker

Controls the operating system or `rolla-node` process, reads memory, records keyboard input, captures screen output, and extracts plaintext or keys.

This attacker is outside the protection goals of the initial protocol.

### Relay Operator

Can forward, delay, drop, duplicate, reorder traffic, observe relay-level metadata, deny service, and collude with a network observer.

Relay support is future scope.

## Security Assumptions

The security model assumes:

1. the operating system and `rolla-node` process are not compromised;
2. users verify peer fingerprints when identity authenticity matters;
3. users select sufficiently strong passphrases;
4. the system random-number generator is secure;
5. selected cryptographic libraries are implemented correctly;
6. private keys are not independently copied or exported;
7. per-chat identities are not reused across unrelated chats;
8. both participants run compatible protocol versions;
9. system time is sufficiently accurate for normal TTL enforcement;
10. a future relay cannot decrypt the end-to-end application layer.

If these assumptions fail, some guarantees may no longer hold.

## Security Goals

### Content Confidentiality

Intermediate network nodes and storage observers must not see message plaintext once application-layer encryption is implemented.

### Transport Independence

Application and protocol logic must not depend directly on a concrete transport implementation. The protocol-facing transport boundary carries bounded encrypted frames and connection lifecycle events.

This supports a simple direct TCP transport first and allows later TLS/WebSocket or relay-compatible transports without rewriting protocol validation or node state ownership.

### Protocol Fingerprint Reduction

The transport boundary should reduce long-term coupling to one stable custom network signature.

This is not anonymity. Phase 1 does not guarantee that traffic is indistinguishable from browser traffic.

### Peer Authentication

A chat must accept only the peer identity approved for that chat.

### Message Integrity and Authorship

Modification of message records or authenticated metadata must be detected. Accepted records must be attributable to one of the two bound signing identities.

### Replay and History Consistency

Old or repeated records must not silently create new chat entries.

The Braided Message Log must detect invalid author-chain links, invalid sequence progression, rollback relative to stored checkpoints, same-author equivocation, and inconsistent reconnect history.

### Local Storage Confidentiality

An offline attacker without the passphrase must not recover message plaintext or private keys from local storage.

### Bounded Processing

Untrusted input must not cause unbounded allocation, unbounded task creation, unbounded queues, infinite retries, or panic-based denial of service.

### Expiration Enforcement

After chat expiration, the official node must reject further protocol activity and delete local chat keys and records. The goal is cryptographic deletion, not guaranteed physical erasure.

## Non-Goals

The initial design does not guarantee:

* protection of a compromised endpoint;
* prevention of screenshots, photographs, or manual copying;
* control over modified clients;
* deletion of plaintext retained by a peer;
* network-level anonymity;
* IP-address hiding;
* peer-relationship privacy for direct connections;
* resistance to global traffic analysis;
* protocol indistinguishability from normal browser traffic;
* traffic padding or cover traffic;
* censorship resistance;
* complete denial-of-service resistance;
* post-compromise security;
* forward secrecy after long-term chat-key compromise;
* Signal Double Ratchet guarantees;
* physical erasure of every SSD copy;
* protection against coercion;
* availability when both peers lose their local logs;
* secure real-world identity verification without fingerprint checking.

## Threats and Mitigations

| ID | Threat | Main mitigations | Residual risk |
| --- | --- | --- | --- |
| T-NET-01 | Passive interception | Application-layer encryption in later milestones; encrypted transports where configured | Phase 1 TCP has no confidentiality. Metadata remains visible. |
| T-NET-02 | Active traffic modification | Transport integrity where available; AEAD and signatures in later milestones | Attackers may still drop or delay traffic. |
| T-NET-03 | Unexpected peer connection | Expected peer identity, one-time join token, explicit approval | Invite replacement remains possible before fingerprint verification. |
| T-NET-04 | Oversized or malformed frames | Pre-decode size limits, bounded codecs, typed errors | Repeated invalid traffic may still consume limited resources. |
| T-NET-05 | Handshake or request flooding | Connection limits, timeouts, bounded queues, one active peer | Full DoS resistance is not guaranteed. |
| T-NET-06 | Stable custom protocol fingerprint | Transport abstraction; future TLS/WebSocket transport | No Phase 1 indistinguishability or traffic-analysis resistance. |
| T-ID-01 | Identity or invitation substitution | Signed invite, expiry, strict decoding, fingerprint verification | A fully replaced invite can still point to an attacker. |
| T-ID-02 | Identity reuse linking chats | Fresh per-chat identities | IP and behavioral metadata may still link users. |
| T-MSG-01 | Message modification or forgery | AEAD authentication, signatures, canonical records, bound participant set | Compromised signing keys allow valid forgery. |
| T-LOG-01 | Replay, rollback, deletion, or equivocation | Chat ID, author sequence, record hashes, checkpoints, Braided Message Log validation | Lost local state weakens detection. |
| T-SYNC-01 | Malicious synchronization batch | Batch-size limits, signatures, chain validation, checkpoint validation, validate before commit | Peer can refuse to provide required records. |
| T-STORE-01 | Offline storage disclosure or tampering | Passphrase-protected vault, encrypted envelopes, authenticated encryption | Weak passphrases permit guessing; files may be destroyed or rolled back. |
| T-STORE-02 | Plaintext left on disk | No plaintext persistence, explicit export boundary | OS swap, crash dumps, and backups may retain data. |
| T-KEY-01 | Key reuse or secret logging | Explicit key hierarchy, domain separation, secret-redaction rules | Implementation mistakes remain possible. |
| T-TIME-01 | System-clock rollback extends chat | Persist last observed time; avoid moving effective time backwards | A compromised endpoint can bypass TTL. |
| T-UI-01 | Browser API accessed by another local page | Loopback binding, session authentication, origin and host validation | A compromised browser or local machine remains out of scope. |
| T-REL-01 | Relay reads, delays, or drops traffic | End-to-end application encryption; no relay trust for plaintext or keys | Relay observes metadata and may deny service. |
| T-AVAIL-01 | Peer refuses service | Timeouts, local offline writing, clear state reporting | The protocol cannot force a peer to reconnect. |
| T-PROC-01 | Panic from untrusted input | No panic-based control flow on external paths, fuzzing, negative tests | Internal defects may remain. |

## Failure Handling

Security failures must be explicit.

The node must not silently recover from invalid signatures, ciphertext-authentication failure, rollback, same-author equivocation, corrupted vault data, invalid chain links, or unexpected peer identity.

A failure must:

* avoid mutating accepted state;
* return a typed error;
* avoid exposing secrets;
* stop or restrict affected protocol operations.

## Logging Rules

Logs must not contain:

* message plaintext;
* vault passphrase;
* vault-unlock key;
* private keys;
* chat master secret;
* derived message keys;
* local storage key;
* complete invitation tokens;
* decrypted vault contents.

Normal logs should minimize full peer identifiers, full network addresses, exact message sizes, and precise activity timing.

## Required Security Tests

### Phase 1

* reject malformed frames;
* reject oversized frames before large allocation;
* reject unsupported protocol versions;
* reject unknown frame kinds;
* return typed errors for invalid network input;
* avoid panics on invalid network input;
* enforce transport-session bounds once sessions exist;
* reject unexpected peer identity once identity exchange exists;
* handle handshake timeout and unexpected disconnect once handshakes exist.

### Later Milestones

* reject invalid, expired, oversized, or reused invitations;
* reject unexpected transport identities and unapproved peers;
* reject invalid signatures, altered ciphertext, altered authenticated metadata, wrong chat IDs, unexpected authors, sequence gaps, and same-author equivocation;
* verify Braided Message Log author links, peer-observation links, Lamport progression, rollback detection, deterministic display order, and valid offline-branch synchronization;
* enforce connection limits, request limits, timeouts, and concrete transport compatibility with the shared frame contract;
* verify that plaintext does not appear in storage files;
* reject modified encrypted envelopes and invalid vault passwords;
* recover consistent state after restart;
* reject messages and synchronization after expiry;
* delete chat keys and records after expiry;
* fuzz protocol decoders, invitation parsing, and malformed records.

## Security Review Triggers

This threat model must be reviewed when adding:

* browser UI;
* relay support;
* NAT traversal;
* multi-chat runtime;
* OS keychain support;
* attachments;
* native desktop or mobile clients;
* screenshot mitigations;
* duress-password or decoy-vault features;
* key ratcheting;
* new cryptographic algorithms;
* changes to signed or serialized protocol objects;
* changes to the transport abstraction.

## Related Documents

* [`README.md`](README.md) - project overview and current capabilities;
* [`ARCHITECTURE.md`](ARCHITECTURE.md) - component boundaries and architectural decisions;
* [`BRAIDED_LOG.md`](BRAIDED_LOG.md) - message-log semantics and invariants;
* [`ROADMAP.md`](ROADMAP.md) - implementation order and acceptance criteria;
* [`NOT_NOW.md`](NOT_NOW.md) - intentionally deferred features.
