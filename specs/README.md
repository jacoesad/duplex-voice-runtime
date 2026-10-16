# Change Specifications

`specs/` is the tool-independent, canonical entry point for change records
shared by all Agents.

## Change IDs

Before starting a non-trivial feature, fix, or architectural change, search for
an unfinished change with the same goal. Reuse it when one exists; otherwise,
create `specs/<change-id>/` with a unique, verb-led, kebab-case `change-id`.

## Change Files

Each change contains three files with distinct responsibilities:

- `spec.md` defines the change-specific motivation, scope, requirements, and
  scenarios.
- `tasks.md` defines ordered implementation work, dependencies, and current
  task status.
- `checklist.md` defines acceptance checkpoints and the evidence required to
  close the change.

Do not change task or checklist status without the corresponding implementation
or acceptance evidence.

## Spec Schema

Every `spec.md` starts with its title followed by this metadata block:

```markdown
- Change ID: `<change-id>`
- Status: `proposed`
- Scope: <concise phase, subsystem, or governance boundary>
- Created: `YYYY-MM-DD`
```

`Change ID` must match the directory name. `Status` must use one of the
lifecycle values below, and `Created` records the proposal creation date rather
than the date of a later edit.

The standard core contains `Why`, `Goals`, `Non-goals`, `Impact`, and
`Requirements`. Delta-style records may split the last section into
`ADDED Requirements` and `MODIFIED Requirements`. Requirements include their
observable scenarios. Add supplemental sections such as `What Changes` when
they improve the record. Add `Design`, `Failure handling`,
`Compatibility and migration`, and `Open questions` only when they apply. Do
not create empty sections.

## Requirements and Traceability

Each requirement heading uses a change-local, unique identifier in the form
`REQ-NNN`, allocated sequentially from `REQ-001`. After a change is approved,
do not renumber an identifier or reuse an identifier that was removed or
replaced.

Every top-level task in `tasks.md` references at least one valid requirement ID.
Every checkpoint in `checklist.md` starts with one or more valid requirement IDs
and points to real code, documentation, test, command result, or other reviewable
evidence. References may be many-to-many, but they must describe the
requirements the task implements or the evidence actually demonstrates.

Use code-formatted references so Markdown does not interpret IDs as links:

```markdown
## Task 1: Define the contract `[REQ-001, REQ-002]`

- [ ] `[REQ-001]` The focused contract test passes.
```

## Lifecycle

Changes use these status values and transition conditions:

- `proposed`: the three change files are ready for review. Product code and
  long-term documentation remain unchanged.
- `approved`: the documented scope has received explicit approval. Approval
  permits implementation but does not imply that implementation has started.
- `in-progress`: implementation of at least one approved task has started.
  Keep `tasks.md` current and update affected long-term documentation.
- `completed`: every task and checkpoint has evidence, affected long-term
  documentation reflects the result, and required repository checks pass.
- `superseded`: a newer change replaces this change. Record the replacement
  change ID in the superseded spec.

A new proposal starts as `proposed`, explicit approval moves it to `approved`,
and beginning implementation moves it to `in-progress`. Meeting all completion
conditions moves it to `completed`. A change that is replaced moves to
`superseded` and identifies its replacement.

## Amendments

Classify a change discovered during implementation before continuing:

- An implementation detail that does not change approved scope, observable
  behavior, acceptance criteria, or compatibility updates only `tasks.md`. The
  change remains `in-progress`.
- A material amendment to an `approved` or `in-progress` change pauses affected
  implementation. Update `spec.md`, `tasks.md`, and `checklist.md`, return the
  status to `proposed`, and obtain explicit approval before moving through
  `approved` to `in-progress` again.

An approved requirement may keep its existing ID when an edit only clarifies
the approved meaning. When observable behavior or another contract changes,
allocate a new `REQ-NNN`, do not reuse the old ID, and record which requirement
the new one replaces.

Preserve completed tasks as completed when an amendment requires more work.
Add explicit rework or migration tasks instead of making completed work appear
undone. Reopen any checklist checkpoint whose evidence is no longer valid and
close it only with new evidence for the amended contract.

Do not reopen a `completed` change. Record later work in a new change, and mark
the completed change `superseded` only when the new change actually replaces
it.

## Documentation Boundary

`docs/` owns the authoritative guidance for stable architecture and engineering
principles. A `specs/<change-id>/` directory is the historical contract for
one change and owns its requirements, implementation plan, status, and
acceptance evidence. Change documents explain why and how the project changed;
they do not replace documentation of the resulting project state.

Engineering guides in `docs/` describe reusable principles and methods.
Concrete API choices, internal state designs, numerical defaults, test names,
test counts, and command results belong to the change that implements them.
Current capabilities and runnable commands belong in the project README;
public API examples belong in code documentation and runnable examples.
See the [documentation index](../docs/README.md#ownership-boundaries) for
the complete ownership boundary.

Keep completed change records under `specs/`; completion is not a reason to
delete them. If the number of completed records later makes navigation or
maintenance difficult, a separate change may introduce `specs/archive/YYYY/`
and define link-preserving archival rules.
