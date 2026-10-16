# Contributing

Thank you for contributing to Duplex Voice Runtime.

## Start Here

- Follow the [development guide](docs/development.md) for the vertical-slice
  loop, branch and merge request workflow, definition of done, documentation
  rules, and required commands.
- Follow the [testing guide](docs/testing.md) for test placement, deterministic
  actor tests, fake controls, and test scopes.
- Follow the [provider adapter guide](docs/provider-adapters.md) when adding an
  external runtime, service, storage, or transport.
- Check the [specification](docs/spec.md) for architecture, invariants, phase
  scope, and acceptance criteria.
- Read [SECURITY](SECURITY.md) before working in a security-sensitive area or
  reporting a vulnerability.

## Change Approval

Before coding a non-trivial feature, fix, or architectural change, search
`specs/` for an unfinished change with the same goal. Establish a new
change when none exists, or reuse the matching change, and obtain explicit
approval before implementation. Follow the
[specification-driven change workflow](docs/development.md#specification-driven-change-workflow)
for the owning process and required change documents.

## Submission Expectations

Keep each contribution focused and include tests for new behavior and
regressions. Merge requests should explain:

- The behavior being added or changed.
- The invariants affected.
- The tests that demonstrate the behavior.
- Any native runtime, model, or deployment dependency introduced.
- The licensing implications of new dependencies or model weights.

Run the definition of done and complete command set from the
[development guide](docs/development.md) before requesting review.

Do not commit build artifacts, credentials, recordings containing private data,
or proprietary model weights.

## Licensing

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this project is licensed under both the Apache License,
Version 2.0 and the MIT License, at the user's option, without additional terms
or conditions.
