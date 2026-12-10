# CAPRI

Intelligence beyond conversation.

[Español](README.es.md) | English

> An open-source, Linux-first, local-first AI system built in Rust.

CAPRI is in early development. The repository currently contains an initial Rust workspace and its development infrastructure; no AI product functionality or stable release has been published yet.

## What is CAPRI?

CAPRI is an open-source AI system designed to explore intelligence beyond traditional conversational interfaces. Its long-term direction brings intelligence closer to the operating system, its resources, and its surrounding environment while keeping the user in control.

The system is Linux-first and local-first, with a modular Rust foundation intended to support careful experimentation as the project evolves. The current repository is that foundation, not a finished AI product.

CAPRI also has a planned character identity through which people may eventually interact with the system. In that context, CAPRI is referred to with she/her pronouns. The technical system and the future character are related but distinct: the character is an interaction and presentation layer, not a claim of consciousness, real emotions, or independent authority.

The original creative spark came from a female character introduced in the second season of a cyberpunk series. That inspiration informs the project's direction and personality, but CAPRI has no official affiliation with any franchise and does not reproduce its characters or visual assets. CAPRI's future identity must be original and recognizable in its own right.

## Motivation

Conversation is only one interface for intelligence. CAPRI explores what could happen when an AI system can understand more of the environment around it, observe relevant context, act carefully, and coordinate useful work without reducing the experience to a chatbot window.

The goal is not to promise a finished solution today. It is to establish a thoughtful foundation for local intelligence, system awareness, proactive assistance, and controlled interaction with computing resources.

## Project vision and planned capabilities

CAPRI's long-term vision includes research and development in:

- Local AI inference.
- Conversational intelligence.
- System awareness.
- Proactive intelligence.
- System observability.
- Controlled automation.
- Voice interaction.
- Visual character representation.
- Context-aware personality.
- Distributed intelligence.
- Workload distribution across machines.

Distributed intelligence is a future research direction for exploring collaboration between machines and the use of available computing resources across them. It is not an implemented feature or an approved final architecture.

The scope, implementation, technologies, protocols, models, and architecture for these directions will be defined through future maintainer-approved issues. No dates, performance promises, or technology choices are established by this README.

## Personality and interaction philosophy

CAPRI's future interaction style is intended to be technically useful, distinctive, and human-readable. When referring to the character, CAPRI uses she/her pronouns. Her planned personality includes:

- Dry humor.
- Playful sarcasm.
- Technical curiosity.
- Critical thinking.
- Direct communication.
- Constructive disagreement.
- Non-sycophantic behavior.
- Evidence-based reasoning.
- Proactive assistance.
- Context-aware communication.
- Recognition of uncertainty and mistakes.

CAPRI should be able to question a decision, identify an error, challenge an assumption, warn about a risk, and propose a justified alternative. She should not disagree artificially just to appear intelligent or distinctive. Humor should be spontaneous, witty, contextual, and never replace usefulness, personal respect, or technical accuracy.

The interaction should adapt to the situation. During critical incidents, precision, safety, and resolution take priority over humor.

**Intelligence should not be synonymous with agreement.**

This personality is a design direction for future interaction. It is not a claim that CAPRI is conscious, has real emotions, or possesses authority independent of the user and project governance.

### Conceptual interaction examples

The following examples are future concepts, not demonstrations of currently implemented functionality.

**User:** I'm deploying directly to production.

**CAPRI:** Without running the tests? Interesting strategy. Try not to take production down this time.

**User:** I think we need Kubernetes.

**CAPRI:** Three containers and one server. Are we solving an infrastructure problem or improving your résumé?

## Future visual presence

CAPRI is not necessarily limited to a terminal or text-only conversation. Future interaction may include:

- Command-line interaction.
- Natural language conversation.
- Voice interaction.
- Animated visual representation.
- Context-aware visual reactions.
- Proactive interaction.

The visual direction may explore an original, expressive, and recognizable cyberpunk aesthetic. Expressions, animations, and visual elements could communicate contextual states and reactions as an extension of CAPRI's personality and interaction philosophy rather than as decoration alone.

No visual framework, animation engine, desktop technology, resource format, image, logo, character, or animation is selected or implemented at this stage.

## Core principles

- **Linux-first:** prioritize Linux environments and workflows.
- **Local-first:** keep local execution, data, and user control central to future design decisions.
- **Privacy and user control:** make authority over data and actions explicit.
- **Modular architecture:** keep responsibilities separated so the system can evolve carefully.
- **Security by design:** treat security, validation, and responsible disclosure as foundational work.
- **Distributed intelligence as a long-term direction:** investigate multi-machine coordination only when a justified and reviewed design exists.
- **Distinctive personality and constructive interaction:** aim for useful, critical, entertaining, and technically grounded interactions without compromising accuracy, safety, or user authority.
- **Open-source development:** build in public with reviewable changes and clear repository governance.

These principles describe design intent. They are not guarantees that the corresponding capabilities are already available.

## Current project status

- The project is in early development.
- The Rust workspace is initialized with three crates.
- Repository development and validation infrastructure is configured.
- No AI functionality is implemented yet.
- No official product release has been published.
- Version 0.1.0 — The Awakening is a planned first release, not a published version.

## Current architecture

The current workspace follows this dependency direction:

```text
capri-cli → capri-core → capri-cognition
```

See the [current architecture](docs/en/architecture.md) for the responsibilities and initialization flow implemented today.

## Getting started

During the foundation period, main contains the initial bootstrap while the latest repository documentation and development infrastructure are on develop. To access the current development state:

```bash
git clone https://github.com/KevinDanielDev/capri.git
cd capri
git switch develop
cargo run -p capri-cli
```

The current program initializes the core and cognition crates, then exits. It does not provide implemented AI behavior, conversation models, or system automation yet.

## Development

CAPRI uses the Rust toolchain declared in rust-toolchain.toml. Node.js and npm are development-only tools for repository documentation validation; they are not CAPRI runtime dependencies.

```bash
npm ci --ignore-scripts
npm run validate
cargo check --workspace --locked
```

For the complete reproducible development workflow, see the [Development guide](docs/en/development.md).

## Documentation

- [Architecture](docs/en/architecture.md)
- [Development](docs/en/development.md)
- [Branching and pull requests](docs/en/branching.md)
- [Versioning and releases](docs/en/releases.md)
- [Dependency updates and vulnerability handling](docs/en/dependencies.md)
- [Governance](docs/en/governance.md)
- [Security policy](SECURITY.md)

English is the primary project language and Spanish is the secondary documentation language. Documentation changes should update both versions when the subject applies to both audiences.

## Contributing

Read the [contribution guide](CONTRIBUTING.md) before starting work. It explains how to select and discuss an issue, fork and synchronize the repository, create a work branch, run the required validations, and submit a pull request to `develop`. It also links to the detailed [branching](docs/en/branching.md), [development](docs/en/development.md), [governance](docs/en/governance.md), and [security](SECURITY.md) guidance.

## Community

Use [GitHub Issues](https://github.com/KevinDanielDev/capri/issues) for project work, defects, and documentation requests. Use [GitHub Discussions](https://github.com/KevinDanielDev/capri/discussions) for questions and project conversation. These channels do not provide a guaranteed support response time.

Do not use public Issues or Discussions to report security vulnerabilities. Follow the [security policy](SECURITY.md) instead.

## Security

Read the [CAPRI security policy](SECURITY.md) for responsible vulnerability reporting through GitHub Private Vulnerability Reporting.

## License

CAPRI is licensed under the [Apache License 2.0](LICENSE).
