# Agent Development

This guide covers the day-to-day implementation loop. The
[specification](spec.md) remains the authority for architecture, invariants,
phase scope, and acceptance criteria.

## Work in Vertical Slices

During implementation, build one observable behavior through the runtime at a
time:

1. **Contract:** Define the smallest typed request, result, identity, error, and
   lifecycle behavior needed by the slice. Check it against the specification.
2. **Deterministic fake:** Implement a local fake that exposes inputs and lets
   tests control completion, failure, delay, and cancellation without network
   access.
3. **Actor integration:** Route the contract through `SessionActor`. The actor
   admits work, validates identities, owns state transitions, and decides which
   results remain eligible.
4. **Failure cases:** Cover stale results, duplicate events, provider errors,
   pending work, delivery settlement, cancellation, and shutdown as applicable.
5. **Real adapter:** Add the external implementation only after the contract
   and actor behavior are stable. Run the same contract cases against fake and
   real implementations where practical.

Do not begin with an SDK wrapper and work inward. A provider integration is
complete only when its result passes through actor arbitration and its terminal
behavior is tested.

## Composition and Injection

Construct effectful dependencies at an application composition root and pass
them through constructors. A binary entry point such as `src/main.rs`, or a
runnable example, can serve as that root. Keep each session's dependencies and
configuration stable for its lifetime.

Inject boundaries that perform effects or have meaningful alternatives, such
as dialog engines, model gateways, ASR/TTS providers, retrievers, tool
executors, storage, transports, clocks, and telemetry exporters. Put runtime
routing or fallback inside an injected router backed by an immutable
per-session configuration snapshot.

Keep these concrete:

- Domain identities and immutable request or event values.
- Generation, revision, and delivery state owned by `SessionActor`.
- Small deterministic transformations with no external effect.
- Actor messages and state transitions that enforce correctness.

Avoid a generic provider interface, mutable service locator, interface per
struct, or abstraction created only for a possible future implementation.
Introduce a port when a vertical slice needs an effect boundary, controlled
fake, or real alternative.

## Phase Discipline

Before coding, identify the active phase and its acceptance criteria in the
[specification](spec.md). Keep the change inside that phase unless the merge
request explicitly changes the plan.

- Do not add future directories, dependencies, or framework layers without a
  behavior that uses them now.
- Keep unimplemented capabilities described as planned; do not document them as
  available.
- Record an architectural, invariant, phase, or non-functional change in the
  specification before relying on it in code.
- Prefer a short exploratory spike when an open decision needs evidence. Remove
  unused spike code or turn the result into a tested vertical slice.

## Branch and Merge Request Workflow

1. Branch from an up-to-date `main` using a focused prefix such as `feat/`,
   `fix/`, `docs/`, `test/`, `refactor/`, or `chore/`.
2. Keep each branch and merge request focused on one behavior or infrastructure
   change.
3. Make reviewable conventional commits; separate unrelated cleanup.
4. Rebase or merge the latest target branch according to repository policy,
   resolve conflicts locally, and rerun required checks.
5. In the merge request, describe behavior, affected contracts, evidence,
   dependencies, and operational or licensing impact.

Do not commit build output, credentials, private recordings, or proprietary
model artifacts.

## Definition of Done

A slice is done when:

- Its contract and ownership are clear and consistent with the specification.
- The deterministic fake and actor integration exercise the same boundary.
- Success, relevant failures, stale identity, cancellation, and shutdown paths
  are covered.
- Queues and concurrency are bounded, and external work has explicit timeout
  and cancellation behavior.
- Delivery and side effects settle only from authoritative evidence.
- The composition root can select the implementation without changing domain
  logic.
- Public APIs and examples are understandable, and changed behavior is
  documented in the owning document.
- Formatting, tests, documentation tests, and lint checks pass.

## Documentation Updates

Update the document that owns the changed information:

- Architecture, invariants, phases, acceptance, or non-functional requirements:
  [specification](spec.md).
- Daily implementation workflow or verification tools: this guide.
- Test placement, scope, or technique: [testing](testing.md).
- External adapter implementation rules:
  [provider adapters](provider-adapters.md).
- Current capabilities and runnable entry points: [README](../README.md).
- Contribution policy or submission requirements:
  [CONTRIBUTING](../CONTRIBUTING.md).
- Vulnerability reporting or security-sensitive areas:
  [SECURITY](../SECURITY.md).

Link to existing guidance instead of copying it. Update the documentation index
when adding a new guide.

## Commands

Use focused checks while iterating; replace the filter placeholder with the
behavior under test:

```bash
cargo check
cargo test <test-filter>
cargo test --doc --all-features
```

See the [README](../README.md) for current runtime and example commands.

Run the full local checks before opening or updating a merge request:

```bash
cargo fmt --check
cargo test --all-targets --all-features
cargo test --doc --all-features
cargo clippy --all-targets --all-features -- -D warnings
```
