# Releases

## Unreleased

- Accept any `bake` from 0.20, without an upper bound, so that a task package and the task libraries it links keep resolving to one `bake` when a new major version is released, rather than registering tasks with two.
- Recommend an open-ended minimum requirement when adding `bake-agent-context` to a task package, and note that projects using `base-project` already link it.

## v0.4.6

- Install the Bake launcher from the `cargo-bake` package in the getting started guide, instead of the retired `socketry-cargo-bake`.

## v0.4.5

- Require `bake` 0.20 or later, instead of any 0.x version, so that Cargo resolves this crate to the same `bake` as a task package that requires `bake` 0.20.2. In a workspace whose `rust-version` is below the 1.88 that `bake` 0.20.2 declares, Cargo resolved the old requirement to `bake` 0.19.2, which declares none, and the task package failed to compile against two `bake` versions.

## v0.4.4

- Declare Rust 1.88 as the minimum supported version in `rust-version`, as required by the let-chains in this crate and in `bake` 0.20.

## v0.4.3

- Parse and write front matter with the pure-Rust `yaml-rust2`, removing the dependency on the unmaintained `unsafe-libyaml`.

## v0.4.2

- Depend on `base-markdown` under the `base-rs` organization, replacing `core-markdown`.

## v0.4.1

- Migrate to the source-backed `core-markdown` document AST, preserving supported Markdown behavior and source bytes.

## v0.4.0

- Use `core-markdown` in place of `socketry-markdown`.

- Resolve context source filenames before installed skill names and show authored content consistently.

- Install unfamiliar context types as ordinary guidance so providers can introduce new types.

- Store resolved skill provenance in `SKILL.md` front matter under `metadata`, with `metadata.type: skill` declaring skills.

- Preserve authored names, descriptions, additional metadata, and the original Markdown body using native front matter AST nodes.

- Share loaded documents between context and skill installation, and use direct writes with rerunnable progress.

- Discover dependency guidance through installed Markdown files and the list/show commands. Remove generated indexes and the `agent:context:index` task.

## v0.3.3

- Use Cargo-selected dependency versions and generated task links in setup instructions.

## v0.3.2

- Adopt `socketry-project` 0.3.7 for shared project tasks and Markdown normalization.
- Require the aggregate test and coverage result for pull request merges.
- Refresh dependency examples and repository-owned agent guidance.

## v0.3.1

- Require `socketry-markdown` 0.2.0 or newer for safe inline Markdown serialization.

## v0.3.0

- Expose the context API and Bake task adapters from the crate root, removing the redundant `agent::context` path while preserving all `agent:context:*` tasks.
- Keep the private task executable on compatible Bake 0.x and current task-library releases.

## v0.2.2

- Declare compatibility with the Bake 0.x API so task libraries can share one task registry when upgrading to crate-derived task namespaces.

## v0.2.1

- Use the shared `socketry-project` Releasing skill for the standard release process and remove references to the duplicate Bake Cargo publishing context.

## v0.2.0

- Write the context index to `.agents/context/index.md` without creating or modifying the repository owner's `agents.md`.
- Install the usage guide as the `bake-agent-context-usage` skill.
- Keep generated context and dependency-provided skills out of Git using local excludes, while allowing projects to track their own skills.

## v0.1.5

- Explain how to organize reusable package context and repository-only agent instructions.

## v0.1.4

- Install dependency-provided Agent Skills from context documents with YAML front matter.
- Install context and skills together with `agent:context:install`, keeping skill documents and resources out of the context index.
- Prefix installed skill names with their provider's Cargo package name.

## v0.1.3

- Parse context documents and update the generated index with the Markdown AST.

## v0.1.2

- Create or update GitHub Releases after successful crates.io publication.
- Resolve the local task crate during version updates.

## v0.1.1

- Switch the runtime dependency from `socketry-bake` to `bake` 0.17.0.

- Add shared Rust context for Socketry crate development.

- Keep project-owned `.agents/` guidance while ignoring generated `.agents/context/` files.

## v0.1.0

- Add Bake tasks to list, inspect, and install dependency context, then maintain a generated `agents.md` section with links and summaries.
- Include Rust usage guides and the language-agnostic Agent Context specification in the crate.
