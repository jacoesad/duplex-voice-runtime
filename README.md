# Duplex Voice Runtime

A real-time, full-duplex voice agent runtime written in Rust.

The project starts with a typed session and dialog core, then adds a minimal
tool/retrieval loop, streaming media, barge-in, telephony, and production
infrastructure.

Start with the [documentation index](docs/README.md). See the
[specification](docs/spec.md) directly for architecture, invariants, and the
staged delivery plan.

## Status

The Phase 0-1 minimal text-dialog slice is implemented. It provides typed
identities, a bounded single-owner session actor, a deterministic dialog fake,
and delivery-confirmed in-memory history. It does not yet provide speech,
streaming media, tools, retrieval, persistence, or telephony.

Session and delivery handles have independent lifetimes; pending delivery
settlement is bounded to 32 entries, and confirmed history is ordered by main
round rather than confirmation arrival.

Canceling a candidate wait preserves its result for the next call. Detailed
design and acceptance evidence are recorded in the
[text-dialog change](specs/implement-text-dialog-loop/spec.md).

The default binary is a development bootstrap that wires the runtime to
deterministic fake input and providers. It is not yet a production server.

## Design goals

- Keep session, cancellation, interruption, and delivery correctness in Rust.
- Use one state-owning actor per call.
- Keep prompt, history, tools, and retrieval behind an explicit dialog boundary.
- Reject stale model and audio output with generation identities.
- Apply bounded queues and explicit backpressure throughout the pipeline.
- Support native runtimes and remote providers behind narrow Rust adapters.
- Inject effectful providers and policies explicitly at construction time.
- Keep domain identities and actor-owned state concrete rather than hiding them
  behind dependency-injection interfaces.

## Planned architecture

```text
PSTN / SIP / WebRTC
        |
  media transport
        |
     SessionActor <----> DialogEngine ----> ModelGateway
       /   |   \             |
     ASR  TTS  ToolExecutor  +----> Retrieval
       \   /
      playback
         |
 state and telemetry
```

The implementation proceeds through independently testable milestones:

1. Domain identities, orthogonal states, and deterministic event replay.
2. Text-only dialog engine with prompt and history snapshots.
3. One idempotent tool loop and one fake retrieval path.
4. Offline WAV speech loop.
5. Real-time streaming media and intelligence.
6. Full-duplex barge-in with round and delivery semantics.
7. Persistence, configuration snapshots, and event records.
8. SIP telephony.
9. Reliability, performance, and multi-instance deployment.
10. Optional outbound-calling product capabilities.

## Development

See the [development guide](docs/development.md) for the implementation loop,
composition rules, workflow, and commands. Test placement and deterministic
actor techniques are documented in the [testing guide](docs/testing.md).
Contribution policy is in [CONTRIBUTING.md](CONTRIBUTING.md).

Run the current text-dialog slice locally:

```bash
cargo run
cargo run --example text_dialog
```

Both entry points submit a fixed text input, confirm delivery, print
`Echo: hello`, and shut down. Run its public contract tests with:

```bash
cargo test --test text_dialog_loop
```

## Security

Please report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md).

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

Third-party libraries, native runtimes, and model weights may use different
licenses. Users are responsible for reviewing those licenses before
distribution or commercial use.
