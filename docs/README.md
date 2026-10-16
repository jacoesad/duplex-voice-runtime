# Documentation

This directory contains the public technical documentation for Duplex Voice
Runtime. Start here to find the document that owns a decision instead of
repeating guidance across files.

## Guides

- [Specification](spec.md) owns architecture, domain invariants, implementation
  phase goals, acceptance criteria, and non-functional requirements.
- [Development](development.md) owns the day-to-day Agent development loop,
  dependency wiring principles, branch workflow, definition of done, and
  verification commands.
- [Testing](testing.md) owns test placement, test scopes, deterministic actor
  test techniques, fake controls, and verification methods.
- [Provider adapters](provider-adapters.md) owns the implementation guidance and
  acceptance checklist for external provider, storage, and transport adapters.
- [Contributing](../CONTRIBUTING.md) owns contribution policy, submission
  expectations, and licensing terms for contributions.
- [Security](../SECURITY.md) owns vulnerability reporting and identifies
  security-sensitive areas.

## Ownership Boundaries

Keep reusable principles and methods in the engineering guides. References to
Rust, Tokio, test directories, and domain concepts may clarify those methods;
individual test names, counts, implementation inventories, fixed runtime
defaults, and function-specific designs belong to the implementing change.

Keep architecture and invariant definitions in the specification. Interface
and repository sketches describe design intent rather than current APIs.
Guides explain how to implement or verify the specification's contracts without
redefining them or repeating current implementation details.

Keep the requirements, implementation tasks and status, and acceptance evidence
for one change in `specs/<change-id>/`. Those change documents explain
why and how the project is changing; they do not replace the long-term
documents that describe the resulting project. Current capabilities and runnable
entry points belong in the [project README](../README.md). Public API usage
belongs in code documentation and runnable examples. Follow the
[specification-driven change workflow](development.md#specification-driven-change-workflow)
when creating, approving, implementing, or completing a change.

Keep repository entry points brief. The root README introduces the project,
CONTRIBUTING describes contributor expectations, and this index routes readers
to detailed guidance.
