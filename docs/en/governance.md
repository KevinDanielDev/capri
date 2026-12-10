# Governance

[Español](../es/governance.md) | English

This document describes the governance currently established for the CAPRI repository. It does not create support commitments or announce community channels that have not been verified.

## Maintainer authority

`KevinDanielDev` is the current maintainer and retains exclusive merge authority. The maintainer defines product scope, architectural decisions, repository policy, release authorization, and the acceptance of pull requests.

Manual maintainer review is a project workflow gate and is distinct from formal GitHub approval. The sole maintainer cannot formally approve their own pull requests through GitHub, but can review and merge them when the repository checks and rules permit it.

## Repository workflow

Normal development targets `develop` through pull requests. `main` is reserved for the foundation integration, approved releases, and emergency hotfixes described in the [branching guide](branching.md). Shared history must not be force-pushed or rewritten.

Automated agents and contributors must work within an approved issue scope, preserve the repository's validation requirements, and respect the maintainer's merge authority.

## Communication and support channels

Use [GitHub Issues](https://github.com/KevinDanielDev/capri/issues) for defects,
proposals, planned work, and documentation requests. Use [GitHub
Discussions](https://github.com/KevinDanielDev/capri/discussions) for questions,
community conversations, and community proposals.

Report security vulnerabilities through [GitHub Private Vulnerability
Reporting](../../SECURITY.md). Report confidential conduct concerns exclusively
through [capri.opensource@gmail.com](mailto:capri.opensource@gmail.com), as
described in the [Code of Conduct](../../CODE_OF_CONDUCT.md). Do not publish
security or confidential conduct reports in public Issues or Discussions.

These channels do not create a guaranteed support response time, service-level commitment, funding arrangement, or promise that every contribution will be accepted.

## Security and conduct

Security and conduct reports follow separate policies. The [security
policy](../../SECURITY.md) covers vulnerabilities, while the [Code of
Conduct](../../CODE_OF_CONDUCT.md) covers confidential conduct concerns.
