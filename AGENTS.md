# AGENTS.md

Tower of New Menace is a puzzle-adventure game.

Goals of this project:
* Developing a game with extensive compositioning.

Consult additional project instruction and architecture documents linked from there when relevant to the task.

## Code style

- Do not add comments unless the changed code requires an explanation. If an explanation is required, add the shortest complete explanation.
- Do not write large explanatory comment blocks, unless the architecture intent warrants it.
- Do not use emoji.

For Rust code quality and conventions, follow [Lints and code quality](docs/engineering-standards.md#lints-and-code-quality).

## Data and logic separation

Keep data separate from behavior. Do not embed substantial or externally
defined datasets in UI, renderer, or control-flow code. Store such data in an
appropriate data source, retain its provenance, and keep resource resolution
and override policy in the responsible data layer.

## Changelog maintenance

We maintain a changelog in `CHANGELOG.md`. Agents MUST update the current
`Unreleased` section when they complete meaningful changelog-worthy work,
including features, bug fixes and architecture changes. Prioritize
user-visible changes such as documented public API changes, significant bug
fixes and new functionality.

Do not defer entries until a version step. Keep the draft concise and revise it
as the work grows; replace smaller entries when a broader summary is more
useful. Do not rewrite committed version entries except to correct factual
errors. If it is unclear whether work belongs in the changelog or how to
describe it, ask the project owner.

Every completed version uses this opening:

```markdown
## v[major].[minor].[patch]

Released on [date].

[Short summary.]
```

The date is the milestone date even when the milestone remains private. Keep
the summary short. Use only the categories that carry meaningful information,
normally `Features`, `Fixed bugs`, `Architecture` and `Breaking changes`.
Another focused category, such as `Known limitations`, is appropriate when it
materially qualifies the milestone.

## Iterative debugging workflow

Where applicable, use a tight evidence-based loop: establish a baseline 
diagnostic, make one coherent change, run the narrowest headless check for the 
changed subsystem, inspect its structured output, and only then make the next 
change. Where applicable, do not repeatedly change code based only on 
intuition or compile/test success; compare each iteration against the last 
measured result and continue until the relevant diagnostic reaches its target.

## Resolving ambiguity

When a requirement or design choice is ambiguous and there is no one clearly
best option under the project's architecture and coding rules, agents MUST
ask the project owner a focused question before choosing among the viable
options. State the competing choices and their practical consequences. Work
that does not depend on the answer may continue, but do not implement the
dependent choice until the owner responds. If the architecture and coding
rules do establish a clear best option, proceed with it and explain the
reasoning in the handover.
