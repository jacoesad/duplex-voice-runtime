# Provider Adapters

This guide covers real LLM, ASR, TTS, retriever, tool, storage, and transport
adapters. The [specification](spec.md) owns their architectural contracts and
phase timing.

Introduce a capability and its narrow port only when a vertical slice needs
them. The responsibilities below guide that design; they are not an inventory
of implemented capabilities or APIs.

## Correctness Boundary

`SessionActor` retains correctness ownership. It allocates identities, admits
work, owns session state, rejects stale results, arbitrates delivery, and
controls shutdown. An adapter performs bounded external work and reports typed
facts. It must not decide that a generation is current, mutate conversation
history, commit delivery, or bypass tool admission.

Cancellation limits wasted work. Identity validation by `SessionActor` decides
whether a result remains eligible.

## Design a Narrow Port

Define the domain-facing trait before importing an SDK:

- Give one port one capability and one lifecycle.
- Accept typed domain requests and return typed domain results or streams.
- Keep HTTP clients, SDK models, wire payloads, and FFI handles private to the
  adapter.
- Include only configuration and metadata required by the capability.
- Normalize external errors at the boundary.
- Add a method only for a demonstrated actor or dialog workflow.

Avoid a universal `Provider` trait. Streaming, retrieval, effectful tools,
storage, and transport have different settlement and backpressure semantics.

## Session Configuration

Parse environment, files, or secret references at startup into typed
configuration. Resolve routing, model, voice, language, limits, timeout, prompt
version, and policy into an immutable per-session snapshot before spawning the
session.

Do not let an adapter read mutable global configuration during a request.
Retries preserve the logical operation identity while allocating any
contractually required attempt identity. Runtime fallback belongs in an
injected router that follows the same session snapshot.

## Identity and Result Propagation

Carry every correlation identity supplied by the request through queued work,
stream items, errors, and completion. Do not regenerate or infer identity from
connection state or ordering.

Return identity even on late completion and normalized failure so the actor can
settle the original record or reject stale work. Validate provider response
correlation where the protocol supplies it, but leave current-generation and
delivery eligibility decisions to `SessionActor`.

## Timeouts, Cancellation, and Backpressure

- Apply explicit connect, request, idle-stream, and overall deadlines as the
  protocol requires.
- Make cancellation observable by stopping reads, closing streams, or signaling
  workers. Assume cancellation can race with completion.
- Bound request queues, stream buffers, retry counts, and concurrent work.
- Stop polling upstream when downstream capacity is exhausted, or apply the
  documented drop or session-failure policy.
- Never silently drop control, terminal, or settlement events.
- Report timeout, cancellation, overload, and partial-result outcomes
  distinctly.

An adapter must not spawn an untracked task. Every worker needs bounded lifetime
and an observable join or shutdown path.

## Error Normalization

Map SDK, protocol, transport, and native failures into stable domain categories
such as timeout, canceled, unavailable, rate limited, authentication, invalid
request, invalid response, protocol, and internal. Preserve a safe diagnostic
source where useful, but do not make callers parse provider strings or status
text.

Mark retryability only when the operation contract supports it. Tool and
storage retries must preserve idempotency semantics; an ambiguous external
outcome remains unknown rather than becoming a false failure or success.

## Blocking and Native Boundaries

Do not run blocking SDK, codec, inference, filesystem, or FFI work on async
executor threads. Use a bounded worker pool, `spawn_blocking` with an outer
concurrency limit, or a separate process. Keep unsafe code and native handles
inside a small adapter module.

Document runtime library versions, thread-safety assumptions, required native
artifacts, shutdown order, and crash behavior. Prefer process isolation when a
native crash would terminate unacceptable session state.

## Secrets and Logging

- Load credentials from environment or a secret provider, never source code.
- Do not put secrets in typed errors, debug output, metrics labels, or traces.
- Redact authorization headers and provider response bodies.
- Log correlation identities, normalized status, latency, and bounded size
  metadata rather than raw prompts, transcripts, audio, tool payloads, or
  conversation history.
- Validate response sizes, frame metadata, content types, and protocol fields
  before creating domain values.

Follow [SECURITY](../SECURITY.md) for reporting and sensitive-area guidance.

## Capability-Specific Responsibilities

| Adapter | Owns | Does not own |
| --- | --- | --- |
| LLM | Request conversion, streaming protocol, finish reason, usage, and provider error mapping | Prompt policy, current generation, history commit, or tool admission |
| ASR | Audio format conversion and correlated partial/final recognition facts | Input revision policy or dialog admission |
| TTS | Text/voice conversion and correlated audio or terminal facts | Playback eligibility or proof of delivery |
| Retriever | Query conversion, bounded result decoding, and source metadata | Context selection policy or implicit prompt mutation |
| Tool | Execution of an actor-issued permit and idempotent outcome reporting | Deciding whether a planned effect may run or continuing stale dialog |
| Storage | Idempotent persistence of accepted facts and typed read results | Choosing authoritative facts or mutating live actor state |
| Transport | Protocol conversion, bounded I/O, connection events, and authoritative dispatch/terminal evidence | Session, generation, dialog, or history truth |

## Fake-to-Real Parity

Keep a deterministic fake beside each contract before adding a real adapter.
Both implementations should accept the same domain request and produce the same
result and normalized error types. Reuse contract cases for identity
propagation, timeout, cancellation, backpressure, malformed responses, and
shutdown where practical.

The fake should expose controls, not duplicate actor logic. Real-adapter tests
may use a local protocol server or fixture, but default actor tests remain
offline. Tests that require credentials or external services must be explicit
and excluded from the default suite.

## Composition-Root Wiring

Instantiate configuration, clients, adapters, routers, and policies in the
application composition root. Pass the selected implementation into the owning
constructor, then spawn `SessionActor` with dependencies fixed for that
session.

Keep provider selection out of domain values and actor branches. A development
root may select deterministic fakes; a deployed root may select real adapters
or an injected router without changing session logic.

## Acceptance Checklist

- The narrow trait and domain types are reviewed before SDK types spread.
- A deterministic fake covers the contract and actor integration first.
- Per-session configuration is immutable and contains no exposed secret.
- Request, stream, error, and terminal results preserve correlation identity.
- Deadlines, cancellation races, queue bounds, concurrency limits, and shutdown
  are tested.
- Errors are normalized without leaking credentials or sensitive payloads.
- Blocking or FFI work is isolated from async executor threads.
- Retries and ambiguous outcomes preserve idempotency and settlement semantics.
- Fake and real implementations pass the applicable shared contract cases.
- The composition root selects the adapter through constructor injection.
- `SessionActor` remains the owner of admission, stale-result rejection,
  delivery, and session state.
- The full checks in [development](development.md#commands) pass.
