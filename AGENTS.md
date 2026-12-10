# Repository instructions for automated agents

These instructions apply to Codex and other automated agents working in CAPRI.

## Language and scope

- Keep the conversation with the maintainer in Spanish when requested.
- Keep repository-facing resources, source identifiers, comments, commit messages, branch names, issue content, pull requests, and workflow names in English.
- Work only on one explicitly selected issue at a time.
- Do not implement product features or change the Rust application architecture when the selected issue is repository infrastructure.

AGENTS.md establishes behavioral instructions for automated agents. It does not replace the repository's technical protections, GitHub rules, required checks, permissions, or maintainer decisions.

## Official validation commands

Repository validation uses the versioned Node.js and npm development toolchain declared in `package.json`, `package-lock.json`, and `.node-version`. From a clean clone, install the exact development tools with:

```bash
npm ci --ignore-scripts
```

Use these canonical commands:

```bash
npm run validate
npm run format:write
```

`npm run validate` checks repository formatting and Markdown without modifying files. `npm run format:write` is the explicit local correction command. Prettier covers supported repository configuration files, including YAML. Dedicated semantic validation for GitHub Actions with actionlint is currently out of scope, so workflow semantics remain a known validation limitation. The development tooling is not a CAPRI runtime dependency.

Do not use floating tool versions, globally required installations, temporary configuration files, or paths under `/tmp` as official repository validation commands. Configuration and tool versions must remain versioned in the repository. The `MD013` Markdownlint exception is intentional and documented in `.markdownlint-cli2.jsonc`.

## Issue types

An implementation issue changes repository files, workflows, documentation, or product code within its approved scope. An administrative issue changes GitHub metadata or settings, such as labels, milestones, repository options, or security configuration.

For an implementation issue, inspect the complete issue and dependencies, make the approved local changes, validate them, and stop for maintainer review before publication.

For an administrative issue:

1. Inspect and report the current state.
2. Present the proposed configuration and its impact.
3. Wait for explicit authorization.
4. Apply only the authorized changes.
5. Verify the resulting state through the appropriate GitHub API or local check.
6. Present the final report.

Administrative work must not create artificial commits or pull requests. Do not mix unrelated implementation work into an administrative operation.

## Local review gate

Before implementation, read the complete issue, its dependencies, and its acceptance criteria. Update the local `develop` branch, create an appropriate temporary branch, and make only the changes required by that issue.

After implementation:

- Review the complete diff, including new and deleted files.
- Run the relevant validation commands.
- Report the branch, files, decisions, validation results, acceptance criteria, risks, and proposed atomic commits in Spanish.
- Stop and wait for explicit maintainer authorization.

Do not run `git commit`, `git push`, or `gh pr create` before that authorization. Keep reviewed changes available locally.

## Publication and merge authority

Authorization applies only to the reviewed issue and changes. After authorization, create the agreed atomic Conventional Commits in English, verify the working tree, push the corresponding branch, and open a pull request targeting `develop` unless the documented release or hotfix workflow requires another target.

The maintainer, `@KevinDanielDev`, alone may merge pull requests. The sole maintainer cannot formally approve their own pull requests through GitHub; manual project review remains distinct from formal GitHub approval. Agents must not merge, enable auto-merge, approve on behalf of the maintainer, push directly to protected branches, bypass checks, force-push, rewrite shared history, close issues prematurely, or start the next issue automatically.

An implementation issue is complete only after the implementation has been reviewed, commits authorized, the pull request merged by the maintainer, and its acceptance criteria verified.

An administrative issue is complete only after the authorized changes have been applied, the resulting state verified, and its acceptance criteria satisfied.

Issue closure requires explicit maintainer authorization.

Before closing any issue as completed:

- Verify its acceptance criteria against the implemented or authorized work.
- Mark the checkboxes for criteria that are satisfied.
- Do not close an issue with unexplained pending criteria.
- Obtain explicit maintainer authorization to close the issue.

After each issue, wait for explicit instructions before continuing.
