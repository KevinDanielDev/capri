# Contributing to CAPRI

[Español](docs/es/contributing.md) | English

Thank you for your interest in CAPRI. CAPRI is an open-source, Linux-first,
local-first AI system built in Rust and is currently in early development.
Contributions should help the project evolve carefully without overstating what
is implemented.

## Before you start

Review the existing [issues](https://github.com/KevinDanielDev/capri/issues)
before beginning work. Select an issue whose objective, scope, and acceptance
criteria match the proposed change. If the issue does not cover the change,
discuss it with the maintainer in the issue or in an appropriate GitHub
Discussion before implementing it. Wait for the scope to be confirmed when the
change could affect project direction, architecture, security, or repository
policy.

One issue should be addressed at a time. Product features and architectural
decisions require maintainer direction; do not expand an infrastructure or
documentation issue into product work.

## Fork and clone

Fork the repository on GitHub, then clone your fork and configure the original
repository as `upstream`:

```bash
git clone https://github.com/YOUR_GITHUB_USERNAME/capri.git
cd capri
git remote add upstream https://github.com/KevinDanielDev/capri.git
git remote -v
```

Replace `YOUR_GITHUB_USERNAME` with your GitHub username. The `origin` remote
should point to your fork, and `upstream` should point to the CAPRI repository.

## Prepare the development branch

Normal development is based on `develop`, not `main`. From a fresh clone,
create a local tracking branch for `upstream/develop`:

```bash
git fetch upstream
git switch --create develop --track upstream/develop
```

Before starting work on an existing local clone, synchronize it without
rewriting shared history:

```bash
git fetch upstream
git switch develop
git pull --ff-only upstream develop
```

## Create a work branch

Create a temporary branch from the updated `develop` branch. Use an English
name and one of the repository's supported prefixes:

- `feature/` for a new user- or maintainer-facing capability.
- `bugfix/` for a non-release defect correction.
- `docs/` for documentation-only work.
- `refactor/` for internal restructuring without an intended behavior change.
- `chore/` for repository or maintenance work.
- `ci/` for continuous integration or automation work.

For example:

```bash
git switch --create docs/issue-11-contribution-guidelines
```

Keep the branch limited to the selected issue. Do not force-push or rewrite
shared branch history.

## Make and validate the change

Install the versioned documentation tools without lifecycle scripts:

```bash
npm ci --ignore-scripts
```

Run the repository validation before requesting review:

```bash
npm run validate
git diff --check
```

For Rust changes, also run the applicable locked workspace checks:

```bash
cargo check --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

If dependency auditing is relevant to the change, install the pinned audit
tool and run it:

```bash
cargo install cargo-audit --version 0.23.0 --locked
cargo audit
```

Do not use floating tool versions, unversioned global installations, temporary
configuration files, local absolute paths, or credentials. Do not include
`node_modules`, build artifacts, secrets, or local environment files in a
change. Use `npm run format:write` only when intentionally correcting the
repository's configured formatting.

Documentation changes that affect both audiences must update the English and
Spanish versions. Keep the versions equivalent and add reciprocal language
links where applicable.

## Commits

Use English [Conventional Commits](https://www.conventionalcommits.org/) with
an informative type and, when useful, a scope. Examples:

```text
docs(contributing): add bilingual contributor guidelines
fix(cli): correct startup error handling
```

Keep commits atomic and limited to one logical intention. Do not use generic
messages such as `update files` or `changes`.

## Open a pull request

Associate the work with the existing issue and push the branch to your fork:

```bash
git push --set-upstream origin docs/issue-11-contribution-guidelines
```

Open a pull request from your branch to `develop`. Normal contributions must
not target `main`; that branch is reserved for the documented foundation,
release, and hotfix workflows.

In the pull request:

- Use an English title and description.
- Include `Related issue: #<number>` for the associated issue.
- Explain what changed, what remains out of scope, and which validations ran.
- Describe documentation impact and update both languages when applicable.
- Complete the repository pull request checklist.
- Respond to review conversations and update the branch without rewriting
  shared history.

Ordinary contributions to `develop` use squash merge. Rebase merge is not
permitted. The maintainer performs the final manual review and has exclusive
merge authority; contributors and automated agents must not merge, enable
auto-merge, approve on behalf of the maintainer, bypass checks, or push
directly to protected branches.

All required CI checks must pass before any pull request is merged, regardless
of the type of contribution. Run the local validations relevant to the scope
of your change before requesting review.

## Quality, security, and conduct

Keep changes focused, reviewable, and consistent with the current architecture
and repository policies. Do not introduce product capabilities, dependencies,
security settings, or architectural decisions outside the issue scope.

Contributors and maintainers must follow the [Code of Conduct](CODE_OF_CONDUCT.md).
Report conduct concerns confidentially through the channel described there. Do
not publish confidential conduct reports in public Issues or Discussions.

Report vulnerabilities through the [security policy](SECURITY.md) and GitHub
Private Vulnerability Reporting. Do not publish vulnerability details in
public Issues or Discussions. For project questions and proposals, use the
appropriate [GitHub Issue](https://github.com/KevinDanielDev/capri/issues) or
[Discussion](https://github.com/KevinDanielDev/capri/discussions).

## Contribution terms

CAPRI does not currently require a Contributor License Agreement (CLA) or a
Developer Certificate of Origin (DCO). Contributions remain subject to the
project's license and repository review process.

For the broader repository workflow, see the [branching guide](docs/en/branching.md),
[development guide](docs/en/development.md),
[governance guide](docs/en/governance.md),
[architecture guide](docs/en/architecture.md), and
[security policy](SECURITY.md).
