# Versioning and release strategy

[Español](../es/releases.md) | English

This document defines how CAPRI moves from the continuously integrated `develop` branch to a stable, published version. It applies to product releases and approved hotfix releases; it does not turn the repository bootstrap or foundation integration into a product release.

## Current status

CAPRI is in the `0.y.z` stage of development. The workspace currently declares `0.1.0`, but no product release exists. The first product release is planned as `v0.1.0 — The Awakening` when the maintainer authorizes it. The version must not be incremented automatically, and this documentation issue does not create that tag or release.

The workspace is intentionally versioned from one source of truth:

```toml
[workspace.package]
version = "0.1.0"
```

Each CAPRI crate uses `version.workspace = true`. A release changes the root `workspace.package.version`; crate manifests must continue to inherit it. This keeps the CLI, orchestration, and cognition crates on one release version without introducing independent crate versioning.

The Cargo version is a declared project version, not proof that a product release has been published. A version becomes an official release only after the authorized commit is merged into `main`, the matching tag is created, and the GitHub Release is published.

## Semantic Versioning

CAPRI follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) with the tag format `vMAJOR.MINOR.PATCH`:

| Change                                     | Version component | CAPRI policy                                                            |
| ------------------------------------------ | ----------------- | ----------------------------------------------------------------------- |
| Incompatible public behavior or API change | `MAJOR`           | Increment when stable compatibility is intentionally broken.            |
| Backward-compatible capability             | `MINOR`           | Increment for compatible functionality or a meaningful public addition. |
| Backward-compatible correction             | `PATCH`           | Increment for bug fixes, security fixes, and release-only corrections.  |

While the major version is `0`, the public API and behavior may change between minor versions. The `0.1.0` declaration is the initial planned product version; it is not evidence that the bootstrap commit is releasable. Once a version is published, its contents and tag target are treated as immutable. Corrections require a new version rather than moving an existing version tag.

## Bootstrap, foundation, and product releases

These events are deliberately different:

1. **Initial bootstrap:** the first Rust workspace commit was allowed to enter `main` directly as an exceptional repository setup operation. It is not a product release and must never be tagged `v0.1.0`.
2. **Foundation integration:** after the other repository infrastructure issues are complete, `develop` is integrated into `main` through a pull request, successful checks, and a maintainer merge commit. The deferred second phase of issue #5 is completed as part of this integration. It creates no version change, tag, or GitHub Release.
3. **Product release:** a versioned release branch is integrated into `main`, the maintainer verifies the resulting stable commit, and the maintainer creates the matching tag and GitHub Release.

The foundation integration must finish before the first product release can be considered. The future release process must not use an ordinary `develop` push as a release signal.

## Release process

The maintainer alone has authority to initiate and authorize an official release and create its version tag. After that authorization, GitHub Actions may execute the previously authorized publication of the GitHub Release.

### Preparation

1. Create `release/<version>` from the current `develop`, where `<version>` is the workspace version without the leading `v`, such as `release/0.1.0`.
2. Update the root `workspace.package.version` and release documentation or notes as one coherent release preparation change. Keep all crate manifests on `version.workspace = true`.
3. Confirm the version follows `MAJOR.MINOR.PATCH` and matches the intended tag `v<version>`.
4. Run the required Rust CI checks and review the complete diff. Release preparation must not publish to crates.io, a container registry, or another external distribution platform without separate approval.
5. Open a pull request from the release branch to `main`. The release PR must identify the authorized issue and the exact version.

### Pre-tag validation

The tag must not be created until all of these checks pass:

- The candidate commit is the merge commit produced by the authorized release pull request into `main`, or the authorized hotfix merge commit for a patch release.
- The workspace version read from `Cargo.toml` exactly matches the intended tag version.
- The post-merge CI workflow completed successfully for the candidate `main` commit.
- The intended `vMAJOR.MINOR.PATCH` tag does not already exist.
- The candidate commit is present in `main`'s first-parent history. A normal ancestry check such as `git merge-base --is-ancestor` is useful but insufficient by itself.
- The GitHub API association between the candidate commit and the authorized pull request confirms the expected base branch, head branch, merge commit, and merged state.

For a normal release, the candidate is expected to be the verified tip of `main` after the release merge. For a hotfix, it is the verified tip after the approved hotfix merge. The maintainer must record the relevant pull request and commit before creating the tag.

The release merge uses a merge commit to preserve stable release history. Rebase merge is not permitted. The main ruleset and the documented foundation/release workflow must allow the maintainer to complete this manual integration without routine bypass.

### Tag and post-tag validation

After the maintainer creates the tag, validation must be repeated rather than inferred from the creation command:

- Resolve `vMAJOR.MINOR.PATCH` and verify that it points to the intended commit. Annotated tags must be dereferenced to the final commit before comparison.
- Read the workspace version at that tagged commit and verify an exact match with the tag.
- Confirm that the tagged commit is still on `main` and appears in its first-parent history.
- Reconfirm the authorized release or hotfix pull request association and its merge commit.
- Verify that the release automation attached the expected Linux executable and SHA-256 checksum only after validation succeeded.

If any validation fails, do not move or delete the tag. Treat the version as unusable and prepare a new patch version after the cause is corrected. Existing published tags and releases are not rewritten.

## Hotfixes

1. Create `hotfix/<description>` from the current `main` tip.
2. Make the smallest approved correction and update the workspace patch version when the correction is released.
3. Open a pull request to `main`, run the applicable checks, and merge it manually with a merge commit.
4. Perform the same pre-tag and post-tag validation as a normal release, associating the tag with the authorized hotfix pull request.
5. Synchronize the hotfix from `main` back into `develop` through a pull request using a merge commit when the change is not already present there.

Hotfixes do not bypass review, required checks, tag validation, or the maintainer's release authority.

## Tag protection

The repository will use two independent active Rulesets for version tags matching `refs/tags/v*`:

- **`CAPRI — protect version tag creation`:** require the creation rule. The only planned bypass is the maintainer's GitHub `User` actor for the explicit tag-creation operation. GitHub's accepted actor types must be verified when this Ruleset is applied; the repository must not silently substitute a `RepositoryRole` actor if the `User` payload is rejected.
- **`CAPRI — protect version tag immutability`:** require the `update` and `deletion` rules with no bypass actors. A published version tag cannot be moved or deleted.

These Rulesets are proposals for the repository administration stage and are not created by this documentation issue. Their final JSON must be accepted and verified through the GitHub API before release work relies on them. The tag-creation bypass does not authorize version selection, release publication, or changes to `main`; those remain maintainer-controlled and subject to the release workflow.

## GitHub Releases and artifact integrity

The future release automation attaches the Linux `capri` executable and its SHA-256 checksum to a GitHub Release. The `capri-cli` name remains the crate name. Release notes identify the exact tag, commit, workspace version, validation results, and supported artifact platform. CAPRI does not publish to crates.io, container registries, or external distribution platforms without explicit maintainer approval.

Git tag immutability and release immutability are separate controls:

- A tag Ruleset prevents moving or deleting the `v*` Git reference.
- GitHub Immutable Releases prevent published release assets and their associated tag from being changed while the release exists. GitHub exposes this as a repository/organization capability; the current repository reports it as disabled, and this issue does not enable it. Its enablement will be evaluated during issue #15 together with the draft-publication flow. If enabled, the workflow should create a draft, attach and verify all assets, and publish only after the draft is complete.

If a release is incorrect, publish a new corrective version. Do not replace assets, move tags, or delete history to repair an existing published version.

## Future release automation

Issue #15 will implement the tag-triggered automation. It must run only for `push` events matching `v*`, never for ordinary pushes to `develop`, and must keep these responsibilities independent:

| Job        | Responsibility                                                                                                                                        | Minimum `GITHUB_TOKEN` permission |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| `validate` | Validate the tag, workspace version, stable `main` history, first-parent/PR association, and release preconditions.                                   | `contents: read`                  |
| `build`    | Build the Linux executable with locked dependencies and produce the checksum as an artifact.                                                          | `contents: read`                  |
| `publish`  | Consume the already validated build artifacts, create/update the GitHub Release only when authorized checks pass, and attach the artifacts and notes. | `contents: write`                 |

The workflow should declare `contents: read` at the top level and grant `contents: write` only to the `publish` job. The publish job must not compile project code with write permission. It must depend on the successful validation and build jobs and must not receive unrelated write permissions such as `pull-requests`, `checks`, `actions`, `packages`, or `id-token`.

The workflow does not create the official tag. The maintainer creates the tag only after the pre-tag checks and the authorized `main` integration are complete.

## Recovery and rollback

Release preparation can be corrected on the release branch before its pull request is merged. After a merge or tag exists, the safe recovery path is:

1. Stop publication if validation fails.
2. Keep the existing commit and tag immutable for auditability.
3. Prepare a new patch version from the corrected stable history.
4. Repeat the release and validation process with a new authorized pull request and tag.

Deleting a tag, moving a tag, editing published artifacts, or publishing from `develop` is not a rollback strategy.

## Scope of this issue

This issue establishes the release policy and its English/Spanish documentation. It does not change `Cargo.toml`, create a version tag or GitHub Release, apply tag Rulesets, implement the release workflow, publish artifacts, or begin a product milestone. Those operations require their respective approved issues and explicit maintainer authorization.
