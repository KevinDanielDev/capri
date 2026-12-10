# Dependency updates and vulnerability handling

[Español](../es/dependencies.md) | English

CAPRI uses Dependabot to propose ordinary dependency updates for the Cargo workspace, GitHub Actions, and Node.js development tooling. The update configuration is intentionally separate from release and security-response authority. Node.js and npm are repository-development tools only; they are not CAPRI build, runtime, or distribution dependencies.

## Configuration location and current policy

The configuration file is `.github/dependabot.yml`. GitHub reads this file from the repository's default branch, which is `main`. The file must therefore be integrated into `main` before Dependabot can apply its schedule, even though ordinary version-update pull requests target `develop`.

The policy is:

- Monitor the root Cargo workspace, the workflows under `.github/workflows`, and the root Node.js development manifest.
- Check all three ecosystems weekly.
- Open ordinary version-update pull requests against `develop`.
- Keep Dependabot security updates disabled. The configuration does not opt into security-update pull requests.
- Keep `cargo audit` as a required Rust CI check.
- Preserve maintainer review, required checks, and the documented merge strategy.

`target-branch: develop` applies to ordinary version updates. GitHub security updates are a separate behavior and target the repository default branch when enabled; this is why CAPRI does not enable them as part of this issue.

## Ecosystems

The configuration covers three ecosystems:

| Ecosystem        | Directory | Normal update target | Purpose                                           |
| ---------------- | --------- | -------------------- | ------------------------------------------------- |
| `cargo`          | `/`       | `develop`            | Monitor the workspace manifests and `Cargo.lock`. |
| `github-actions` | `/`       | `develop`            | Monitor action references in `.github/workflows`. |
| `npm`            | `/`       | `develop`            | Monitor development-only Node.js tooling.         |

Dependabot pull requests use the existing English labels `type: maintenance` and `area: dependencies`, and the Conventional Commit prefix `chore(deps)`.

## Ordinary update workflow

1. Dependabot checks all three ecosystems weekly after the configuration is present on `main`.
2. An ordinary version-update pull request targets `develop`.
3. The pull request runs the required Rust CI checks, including `audit`.
4. The maintainer reviews the scope and validation results and merges an ordinary contribution using squash merge.
5. Development-tooling updates for npm follow the same `develop` review path and must not introduce Node.js runtime dependencies.
6. Release branches and stable releases remain governed by the versioning and release strategy; Dependabot does not create tags or releases.

Dependabot does not receive authority to merge pull requests, bypass Rulesets, create tags, publish releases, or modify protected branches.

### Foundation integration verification

Operational verification remains pending until the foundation integration places `.github/dependabot.yml` on `main`. The maintainers must then verify that GitHub reads the configuration and that the first real ordinary update proposal targets `develop`. This verification is a foundation-integration task; this issue does not create artificial dependency pull requests.

## Vulnerability detection and response

This issue evaluates dependency detection mechanisms without changing their remote configuration:

- **Dependency graph:** provides dependency inventory and relationship data that can support vulnerability detection. The corresponding security issue must enable and verify it; this issue does not enable or alter it.
- **Dependabot alerts:** can identify vulnerable dependencies when the repository feature is available and enabled. The corresponding security issue must enable and verify alerts. This issue does not enable alerts or Dependabot security updates, and alerts do not authorize an automatic code change.
- **Cargo Audit:** remains the mandatory `audit` check in Rust CI and refreshes the RustSec advisory database before auditing the workspace.

Disabling Dependabot security updates makes the maintainer responsible for reviewing available alerts and preparing corrections in a timely manner. No automatic security-update pull request is expected from this configuration.

## Stable-versus-development vulnerabilities

The response depends on where the affected version is used:

### Vulnerabilities affecting a stable version

1. The maintainer confirms the affected stable commit and severity.
2. Create `hotfix/<description>` from `main`.
3. Implement and validate the smallest approved correction.
4. Open a pull request to `main` and merge it manually using the hotfix workflow.
5. If the correction is released, apply the documented patch-version, tag, and release validations.
6. Synchronize the correction back into `develop` through a pull request with a merge commit.

### Vulnerabilities affecting development only

1. Create a `bugfix/` or `chore/` branch from `develop`.
2. Implement the correction in a pull request targeting `develop`.
3. Run the required checks, including `audit`.
4. Merge the ordinary contribution using squash merge after maintainer review.

The maintainer must determine whether a vulnerability affects stable behavior or only active development. Dependabot does not make that release decision.

## Default-branch security-update exception

If security updates are ever reconsidered, their default GitHub behavior must be reviewed first: security-update pull requests target `main`, not `develop`. Such a change would require a separate maintainer decision because it affects the release and hotfix workflow. It must not be enabled implicitly by adding `target-branch` to the version-update configuration.

Until that decision is made, alerts and `cargo audit` are detection inputs for maintainer action, while all corrections follow the stable or development workflow above.

## Scope of this issue

This issue adds Dependabot configuration and documents its review and vulnerability-handling policy. The corresponding security issue must enable and verify Dependency graph and Dependabot alerts. Dependabot security updates remain disabled. This issue does not change those remote settings, modify Cargo manifests, add external dependencies, create releases, or change repository Rulesets.
