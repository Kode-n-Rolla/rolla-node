# Braided Message Log

## Purpose

The Braided Message Log is the core conversation model of `rolla-node`.

A chat consists of two independently owned message logs:

```text
Alice log: A1 → A2 → A3
Bob log:   B1 → B2 → B3
```

Each participant permanently stores only records authored by that participant.

The complete conversation is reconstructed by combining both logs during an active session or after reconnect synchronization.

## Message Record

Conceptually, each record contains:

```rust
struct MessageRecord {
    protocol_version: u16,
    chat_id: ChatId,
    author: PublicKey,
    author_sequence: u64,
    previous_author_hash: Option<MessageHash>,
    observed_peer_hash: Option<MessageHash>,
    lamport_clock: u64,
    nonce: Nonce,
    ciphertext: Vec<u8>,
    signature: Signature,
}
```

The exact Rust types and encoding are defined later in the protocol implementation.

## Two Links

Each record may reference two earlier records.

### Author Link

`previous_author_hash` points to the previous record created by the same author.

```text
A1 → A2 → A3
```

For `A3`:

```text
previous_author_hash = hash(A2)
```

This creates an ordered, signed chain for each participant.

### Peer Observation Link

`observed_peer_hash` points to the latest accepted peer record known to the author when the new record was created.

Example:

```text
Alice receives B2
Alice creates  A3

A3.observed_peer_hash = hash(B2)
```

The peer link proves that `B2` was already known to Alice before `A3` was created.

Together, both author logs form a braided structure:

```text
Alice: A1 ─────→ A2 ─────→ A3
          ↘        ↗          ↘
Bob:       B1 ─────→ B2 ─────→ B3
```

## Author Sequence

Each participant maintains an independent sequence number.

```text
Alice: 1, 2, 3, 4
Bob:   1, 2, 3
```

Rules:

1. The first record has sequence `1`.
2. Each new record increments the local sequence by exactly one.
3. Sequence numbers are never reused.
4. A record with a future sequence creates a gap and is not accepted as the next record.
5. An exact previously accepted record is a duplicate.
6. A different record using an already accepted author sequence is a conflict.

A sequence number is meaningful only together with the author identity:

```text
(author, author_sequence)
```

## Record Hash

The record hash is calculated from a canonical representation of all security-relevant fields.

It must bind at least:

```text
protocol version
chat ID
author identity
author sequence
previous author hash
observed peer hash
Lamport clock
nonce
ciphertext
signature or signed payload definition
```

The exact hashing and signing representation must be unambiguous and versioned.

The protocol must not depend on arbitrary JSON serialization for signed or hashed data.

## Lamport Clock

Each node maintains a local Lamport clock.

When creating a record:

```text
next_clock =
    max(
        local_lamport_clock,
        latest_observed_peer_lamport
    ) + 1
```

A record must have a Lamport clock greater than:

* the previous record by the same author;
* the referenced peer record, when `observed_peer_hash` is present.

Lamport clocks describe logical progress, not physical wall-clock time.

They do not prove which of two concurrent messages was created first.

## Causal and Display Order

`rolla-node` distinguishes two forms of ordering.

### Causal Order

A record is causally after each record it references.

If:

```text
A3.observed_peer_hash = hash(B2)
```

then:

```text
B2 happened-before A3
```

### Display Order

Concurrent records may have no causal relationship.

Example:

```text
Alice and Bob disconnect.

Alice creates A4.
Bob creates B3.
```

Neither record observes the other.

Both clients must still display them in the same deterministic order.

The initial ordering rule is:

```text
1. Lamport clock
2. author identity
3. record hash
```

This produces a stable display order but does not claim to reconstruct exact physical chronology.

## Offline Writing

Both participants may create records while disconnected.

Example:

```text
Before disconnect:
A1 ↔ B1

While disconnected:
Alice: A2 → A3
Bob:   B2 → B3
```

Parallel branches from different authors are valid.

```text
cross-author concurrency = valid
same-author conflicting history = invalid
```

After reconnect, both branches are synchronized and merged into one deterministic view.

## Local Ownership

A participant is authoritative only for that participant's own log.

```text
Alice transfers Alice records.
Bob transfers Bob records.
```

A node must never:

* create peer-authored records;
* modify peer-authored records;
* re-sign peer-authored records;
* replace peer history with locally generated data.

Offline messages are stored as their original encrypted and signed records and resent unchanged.

## Remote Checkpoint

A node permanently stores a compact checkpoint of the latest peer state it accepted.

```rust
struct RemoteCheckpoint {
    peer: PublicKey,
    sequence: u64,
    head_hash: MessageHash,
    lamport_clock: u64,
}
```

The checkpoint allows the node to detect later attempts to present:

* a shorter history;
* a different record at the accepted sequence;
* an unrelated replacement chain;
* an invalid continuation.

Peer-authored message history is not permanently stored by default.

## Reconnect Synchronization

On reconnect, both nodes exchange log summaries.

Conceptually:

```rust
struct LogSummary {
    local_head: Option<LogHead>,
    accepted_peer_checkpoint: Option<RemoteCheckpoint>,
}
```

A log head contains:

```text
author
latest sequence
latest record hash
latest Lamport clock
```

### Same-Process Reconnect

If peer records remain in memory, the node requests only the missing suffix.

```text
Known peer records: B1..B7
Remote head:        B10

Request: B8..B10
```

### Reconnect After Restart

After restart, peer records are no longer available locally.

The peer may need to resend its complete unexpired author log.

The receiver verifies that the resent history contains the previously accepted checkpoint.

```text
Stored checkpoint:
B7 / hash(B7)

Received:
B1..B10

Required:
received B7 hash == stored checkpoint hash
```

If the checkpoint cannot be proven, synchronization fails.

## Validation

A remote record is accepted only when all required checks pass.

Recommended order:

1. frame and field-size limits;
2. supported protocol version;
3. correct chat ID;
4. expected author identity;
5. chat is active and unexpired;
6. signature is valid;
7. author sequence is valid;
8. `previous_author_hash` is valid;
9. `observed_peer_hash` refers to an accepted or available record;
10. Lamport constraints are valid;
11. record is not a replay or conflicting version;
12. ciphertext authentication succeeds.

Invalid records must not mutate accepted state.

## Duplicates

An exact record already accepted is processed idempotently.

```text
same author
same sequence
same record hash
→ duplicate
```

A duplicate must not:

* create a second message;
* increment sequence state;
* change the Lamport clock;
* trigger repeated export entries.

## Same-Author Equivocation

Equivocation occurs when one author produces different validly signed records for the same sequence.

```text
Alice sequence 8 → record X
Alice sequence 8 → record Y
```

Because Alice owns her signing key, signatures alone cannot prevent this.

When both versions become visible, `rolla-node` must detect the conflict and stop normal synchronization for the affected log.

The conflict must not be silently resolved by choosing one version.

## Rollback

Rollback occurs when a peer presents history older than previously accepted state.

Example:

```text
Stored checkpoint:
sequence 10 / hash(X)

Peer later claims:
sequence 7
```

The node must reject the rollback.

A peer may resend a complete history after restart, but that history must contain the stored checkpoint and continue from it correctly.

## Missing Records

A record cannot be accepted as a continuous next record when its required parent is missing.

Example:

```text
Expected Alice sequence: 5
Received Alice sequence: 8
```

The receiver should request the missing range instead of inserting record `8` directly into accepted state.

Bounded temporary buffering may be added later, but it is not required for the initial implementation.

## Cross-Link Availability

A record may reference a peer record that the receiver does not currently have in memory.

This can happen after restart.

The record may be structurally valid but cannot be fully inserted into the reconstructed chat until the referenced peer record is synchronized.

The implementation must distinguish:

```text
invalid cross-link
```

from:

```text
valid but currently unavailable dependency
```

The exact temporary representation is decided during the synchronization milestone.

## Persistence

The local node permanently stores:

* its own encrypted records;
* its local log head;
* local sequence;
* local Lamport state;
* the last accepted remote checkpoint.

The local node does not permanently store peer-authored records by default.

While the process is running, validated peer records may remain in memory for chat reconstruction.

## Expiration

All records inherit the lifetime of the chat.

Individual records do not extend or override `expires_at`.

After chat expiration:

* new local records cannot be created;
* remote records cannot be accepted;
* synchronization cannot continue;
* local records and chat keys are deleted.

## Security Properties

Relative to accepted records and stored checkpoints, the Braided Message Log is intended to detect:

* unauthorized record modification;
* broken author-chain links;
* invalid sequence progression;
* missing accepted prefixes;
* rollback;
* duplicate delivery;
* same-author equivocation;
* invalid causal references;
* inconsistent reconnect history.

## Limitations

The Braided Message Log does not provide global consensus.

It cannot prove the existence of a record that was created and deleted before any peer observed it.

A malicious author may create multiple validly signed histories using its own private key. The conflict becomes detectable only after contradictory states are observed or compared against a stored checkpoint.

The log does not prove exact real-world creation time.

It does not prevent a modified client from:

* changing what it displays locally;
* retaining plaintext;
* refusing synchronization;
* deleting its own unsent records;
* terminating the connection.

## Required Error Types

The protocol should distinguish at least:

```text
DuplicateRecord
SequenceGap
InvalidPreviousAuthorHash
UnknownObservedPeerRecord
InvalidLamportClock
InvalidSignature
CiphertextAuthenticationFailed
RemoteRollback
SameAuthorEquivocation
UnexpectedAuthor
WrongChat
ExpiredChat
OversizedRecord
UnsupportedProtocolVersion
```

Names may change, but these conditions must remain distinguishable.

## Required Tests

The initial implementation must include tests for:

1. valid sequential author records;
2. valid cross-linked records;
3. concurrent offline branches;
4. deterministic merge on both nodes;
5. exact duplicate handling;
6. sequence gap rejection;
7. modified record rejection;
8. invalid author-chain link;
9. invalid peer observation link;
10. invalid Lamport clock;
11. rollback against a stored checkpoint;
12. same-author equivocation;
13. complete resend after restart;
14. synchronization of a missing suffix;
15. rejection after chat expiration.

## Core Invariants

1. Each accepted record belongs to exactly one bound participant.
2. Each author sequence increases by exactly one.
3. Each non-initial record references the previous record by the same author.
4. Each peer observation link refers to a record known to the author at creation time.
5. A record's Lamport clock is greater than the clocks of its referenced parents.
6. Exact duplicates are idempotent.
7. Different records at one author sequence are never silently accepted.
8. Previously accepted checkpoints cannot be rolled back.
9. Invalid records never mutate accepted log state.
10. Both nodes produce the same display order from the same valid record set.
