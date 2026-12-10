# Branching and pull requests

[Español](../es/branching.md) | English

CAPRI uses a Git Flow-inspired process. The repository keeps `main` stable and uses `develop` for continuous integration and ongoing development.

## Permanent branches

| Branch    | Purpose                                                 | Normal source of changes                                                    |
| --------- | ------------------------------------------------------- | --------------------------------------------------------------------------- |
| `main`    | Stable, published versions and approved emergency fixes | Foundation, release, and hotfix pull requests                               |
| `develop` | Continuous integration and ongoing development          | Feature, bugfix, documentation, refactor, maintenance, and CI pull requests |

All normal changes must use pull requests. The initial workspace bootstrap was the only authorized direct exception for `main`. Shared branch history must not be force-pushed or rewritten.

## Temporary branches

Create temporary branches from the branch that will receive the work. Use one of these prefixes:

| Prefix      | Use                                                        |
| ----------- | ---------------------------------------------------------- |
| `feature/`  | A new user- or maintainer-facing capability                |
| `bugfix/`   | A correction for a non-release defect                      |
| `hotfix/`   | An urgent correction based on `main`                       |
| `docs/`     | Documentation-only work                                    |
| `refactor/` | Internal restructuring without an intended behavior change |
| `chore/`    | Repository or maintenance work                             |
| `ci/`       | Continuous integration or automation work                  |
| `release/`  | Preparation of a stable release                            |

Use a concise English name that identifies the issue or purpose, for example `docs/issue-4-pull-request-workflow`.

## Normal development

1. Select or create an issue with a clear objective, scope, and acceptance criteria.
2. Update the local `develop` branch from `origin/develop`.
3. Create a temporary branch from the updated `develop` branch.
4. Implement only the work covered by the issue.
5. Use English Conventional Commits, such as `docs(workflow): document pull request process`.
6. Run the relevant formatting, linting, test, audit, and documentation checks.
7. Open a pull request targeting `develop`, link the issue, and complete the pull request template.
8. Address review feedback and keep the branch up to date without rewriting shared history.

Ordinary contributions to `develop` use squash merge. Atomic commits make the pull request easier to review, even though squash merging consolidates them into the integrated change. Rebase merge is not permitted.

## Foundation integration

After the repository infrastructure issues are complete, the foundational state is integrated from `develop` into `main` through an exceptional foundation pull request. This integration:

1. Requires a pull request from `develop` to `main`.
2. Requires all applicable validation checks to succeed.
3. Requires a manual merge by the maintainer.
4. Uses a merge commit to preserve the foundation integration history.
5. Does not create a product version, tag, or GitHub Release.

This is distinct from the initial bootstrap, which was the only direct push exception, and from future releases, which use a release branch and a version tag.

## Releases

[See the detailed versioning and release strategy](releases.md).

1. Create a `release/<version>` branch from `develop`.
2. Validate the workspace version, documentation, release notes, and all required CI checks.
3. Open a pull request from the release branch to `main`.
4. Integrate the release with a merge commit to preserve release history.
5. Create the matching `vMAJOR.MINOR.PATCH` tag and GitHub Release only after the maintainer verifies the release.
6. Synchronize the release changes from `main` back into `develop` through a pull request using a merge commit.

Stable releases must not be published from ordinary pushes to `develop`.

## Hotfixes

Create `hotfix/<description>` from `main`. Open a pull request to `main` for the urgent correction and integrate it with a merge commit. When the change is not already represented in `develop`, open a corresponding pull request to `develop` and synchronize it with a merge commit. The maintainer verifies both integrations and keeps the branches synchronized.

## Pull request requirements

Every pull request should:

- Target `develop` for normal work.
- Target `main` only for the foundation integration, an approved release, or an emergency hotfix.
- Link an existing issue and explain the scope and out-of-scope work.
- Describe validation results and documentation impact.
- Use English for the title, description, and repository-facing conventions.
- Update the English and Spanish documentation when the change affects both language versions.
- Avoid credentials, secrets, local configuration, and build artifacts.
- Use squash merge for ordinary contributions to `develop` and merge commits for foundation, release, hotfix, and synchronization integrations.

Rebase merge is not permitted. Force-push and rewriting shared branch history are not permitted. Contributors must resolve review conversations and must not bypass failed checks or protections.

## Maintainer review and merge authority

Manual review by the maintainer is a project workflow gate and is distinct from a formal GitHub approval. The sole maintainer, `@KevinDanielDev`, cannot formally approve their own pull requests through GitHub. The maintainer may still perform the required manual review and merge when the applicable checks and repository rules permit it. Review requirements should evolve when additional maintainers join.

The maintainer has exclusive merge authority. Contributors and automated agents must not merge pull requests, approve on behalf of the maintainer, enable auto-merge, push directly to protected branches, force-push, bypass checks, or close issues before the acceptance criteria are verified and closure is authorized.

## Automation responsibilities

Automated agents work on one explicitly selected issue at a time. They keep implementation changes local until the maintainer explicitly authorizes the reviewed commits and publication steps. That authorization applies only to the reviewed issue and changes; new changes require a new review.
