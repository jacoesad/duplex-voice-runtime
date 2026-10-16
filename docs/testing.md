# Testing

Tests demonstrate runtime behavior at the smallest useful boundary. The
[specification](spec.md) owns the invariants and phase acceptance criteria; this
guide owns where and how those behaviors are tested.

## Placement

- Put private module-level unit tests in a `#[cfg(test)]` module beside the code
  under `src/`.
- Put public contracts and cross-module flows under `tests/`.
- Put compile-checked public API examples in Rust documentation comments.
- Put runnable demonstrations under `examples/`; examples are not substitutes
  for assertions.
- Add `benches/` only with the first stable, decision-relevant performance
  target.
- Add `fuzz/` only with the first parser, codec, protocol frame, or other clear
  untrusted-input boundary.

Do not create empty test directories in anticipation of later phases.

## Test Scopes

| Scope | Purpose | When to use |
| --- | --- | --- |
| Unit | Isolate transformations, state transitions, validation, and error mapping | When a local invariant can be tested without crossing a public boundary |
| Integration | Verify public contracts across actor, dialog, delivery, or adapter boundaries | When correctness depends on interactions between components |
| Documentation | Compile-check public API usage | When an example teaches callers a supported contract |
| Event replay | Compare accepted effects and final state for a fixed event sequence | When event ordering or arbitration needs reproducible coverage |
| Fault | Control failure, panic, stall, late completion, channel closure, and shutdown | When a contract depends on recovery or lifecycle behavior |
| Benchmark | Measure latency, throughput, allocation, or queue behavior | When a stable target supports a concrete performance decision |
| Fuzz | Explore structured input for panics, hangs, and invalid transitions | When a parser, codec, or protocol accepts untrusted input |

Keep these scopes distinct. A benchmark does not prove correctness, a fuzz
target does not replace contract cases, and an example does not replace an
integration test.

## Checklist Acceptance

Build the acceptance mapping from the active change rather than copying its
specification into this guide:

1. For each requirement scenario in `specs/<change-id>/spec.md`, identify
   the observable behavior and the boundary that owns it.
2. Name the focused test or check that observes that behavior and record its
   result as evidence. Evidence must point to code, documentation, a test, or a
   command; planned replay, benchmark, or fuzz infrastructure is not evidence.
3. Link that evidence to a specific checkpoint in
   `specs/<change-id>/checklist.md`. A checkpoint may cover multiple
   scenarios only when every scenario and result remains explicit.

For Actor behavior changes, apply the relevant rows below. Mark a row not
applicable only when the changed contract cannot affect that behavior.

| Behavior | Required evidence |
| --- | --- |
| Identity | Identities are issued and preserved across affected boundaries; each dimension is checked independently for success and error results, with a matching-result control. |
| Generation | Current work is accepted, while superseded generations cannot regain eligibility. |
| Delivery | Authoritative settlement commits delivery idempotently, and out-of-order confirmations preserve domain history order. |
| Cancellation | Cancellation before enqueue, after queued acceptance, and after reply preserves the contracted recovery and settlement behavior without being the sole correctness mechanism. |
| Closure | Shutdown, independently closed handles, and channel closure obey the lifecycle contract, including cleanup required before a shutdown response. |
| Errors | Provider failures, task panics, and rejected operations reach the owning boundary in normalized form. |
| Backpressure | Exercise full capacity, the documented wait, reject, or shed policy, and capacity release without hidden unbounded work. |
| Late or duplicate events | Late results cannot create stale effects, and duplicate events preserve required idempotency. |

If a checkpoint fails, append a repair task to
`specs/<change-id>/tasks.md`, have a subagent implement the repair, and
rerun the focused evidence before checking the checkpoint again. A change is
not complete until every checkpoint has recorded evidence and the full command
set below passes. See the [development guide](development.md#definition-of-done)
for the broader completion criteria.

## Deterministic Async and Actor Tests

- Prefer `#[tokio::test(flavor = "current_thread")]` unless scheduler behavior
  is the subject of the test.
- Drive progress through typed actor handles, bounded `mpsc` channels,
  `oneshot` controls, and `Notify`.
- Pause provider work at an observable boundary, assert actor state, then
  release the exact request under test.
- Treat `timeout` as a test bound or negative assertion, not as synchronization.
  Do not use sleeps to guess when actor work has completed.
- Retain an observable task completion path, request shutdown, await completion,
  and assert the contract's cleanup outcome when cleanup is part of the behavior.
- Give every test its own actor and fake controls. Do not share mutable global
  state or depend on test order.
- Keep all default tests offline and deterministic.

When event replay is introduced, replay domain events and controlled provider
results rather than wall-clock timing. Assert both the final state and the
ordered effects accepted by the actor.

## Identity and Generation Cases

For behavior that starts or supersedes work, cover the relevant identities:

- Identity allocation follows the domain contract for new and superseded work.
- Provider requests preserve the identity issued by the actor.
- Vary each identity dimension independently while keeping the others valid.
  Cover both successful and failed completions, and include a matching result
  that must still be accepted.
- A current result can cross the next boundary.
- A stale generation cannot produce new delivery, continuation, or side
  effects.
- Cancellation failure or late completion does not restore stale eligibility.
- Duplicate events are idempotent where the contract requires it.

Do not test cancellation alone as the correctness mechanism. Assert identity
rejection independently whenever a late result can be represented.

## Delivery Settlement

Generated output is only a delivery candidate. Tests should prove:

- History remains unchanged before authoritative confirmation.
- A valid confirmation commits the intended exchange.
- Repeating the same confirmation does not duplicate history.
- An unknown identity or a second effective delivery for one round is rejected.
- A candidate not yet dispatched is invalidated when superseded.
- A late terminal fact for already dispatched work can settle its original
  record without making that generation current again.
- Candidates confirmed in reverse order still appear in history by ascending
  `MainRound`.
- Pending delivery remains within its configured bound; test admission at
  capacity and verify that authoritative settlement releases capacity.
- Failure or unknown disposition is not reported as successful delivery.

Use an explicit fake sink to control dispatch and confirmation independently.
Apply equivalent settlement evidence to each sink capability as it is introduced.

## Cancellation and Shutdown

Exercise lifecycle behavior with provider futures that can be deliberately held
pending and whose drop is observable:

- Replacing input aborts superseded work and suppresses its output.
- Explicit shutdown aborts or drains work according to the lifecycle contract and
  waits for task accounting.
- If shutdown promises cleanup before acknowledging the request, hold cleanup
  pending and prove the response remains pending. Release cleanup, then verify
  the response and resource release before awaiting final task completion;
  assertions only after task completion prove eventual cleanup, not ordering.
- Close each external handle independently and check the contract for surviving
  operations, new admission, pending settlement, and committed history.
- Dropping all external handles does not leave the actor alive indefinitely.
- Provider errors reach the owning boundary in normalized form.
- Provider task panics are reported and counted rather than silently hanging the
  session.

Every spawned task needs an observable completion path. Bound tests that could
otherwise hang.

For cancellable request/response operations, interrupt the wait before enqueue,
after the request is queued, and after the reply is sent. At each boundary,
verify the contract for retry or recovery, successful and error outcomes,
duplicate settlement, and capacity release. Cancellation must not silently lose
an accepted result or turn retries into duplicate effects.

## Regression Sensitivity

Run targeted mutations only in an isolated checkout or temporary copy outside
the source workspace, leaving the source workspace unchanged and keeping copied
files separate. Confirm that focused assertions detect the invariant they claim
to protect: bypassing identity validation, allowing duplicate settlement, or
acknowledging shutdown before required cleanup must make the corresponding check
fail. Record the result in the active change's evidence.

## Fake Provider Controls

A deterministic fake should provide the simple offline success path. For
ordering and failure cases, use a test-local controlled fake that can:

- Capture the complete typed request and identity.
- Pause each request independently.
- Complete requests in any order.
- Return a normalized error or close its control channel.
- Panic or remain pending when testing task supervision.
- Expose cancellation by observing that the response receiver or future is
  dropped.

Add controls only when a case needs them. A fake should implement the same port
as the real adapter and return domain values, not SDK or wire types.

## Anti-Patterns

- Network calls, credentials, installed models, or host-specific services in
  default tests.
- Unbounded channels or detached tasks in a test fake.
- Sleeping to coordinate actors.
- Asserting only that cancellation was requested.
- Mutating actor-owned state from public integration tests. Private inline tests
  may isolate internal arbitration, but must retain separate public contract
  coverage.
- Reimplementing production arbitration logic inside the fake.
- Snapshotting unstable debug output instead of typed state or effects.
- Calling synthesized output delivered before sink confirmation.
- Adding benchmark or fuzz scaffolding without a concrete target.

## Commands

Use a focused filter while iterating; replace the placeholder with the behavior
under test:

```bash
cargo test <test-filter>
```

Before completing a change, run the full formatting, test, documentation test,
and Clippy checks:

```bash
cargo fmt --check
cargo test --all-targets --all-features
cargo test --doc --all-features
cargo clippy --all-targets --all-features -- -D warnings
```

The same pre-merge command set is maintained in the
[development guide](development.md#commands). Add benchmark or fuzz commands
when a decision-relevant target is introduced, and record target-specific
commands and results in the active change.
