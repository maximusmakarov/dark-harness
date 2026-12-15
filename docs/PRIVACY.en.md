[Русский](PRIVACY.md) | English

# Privacy Policy

Dark Harness is a local AI-agent tool. The project does not provide its own cloud service
and does not collect telemetry.

## Data stored locally

- session history, settings and caches — in `~/.dshr` (or `DSH_HOME`);
- files and artifacts — in the working directory chosen by the user;
- provider secrets and plugin tokens — in the local configuration; they are not sent to
  the Dark Harness project.

## Network connections

Dark Harness connects only to addresses configured by the user: the model provider,
MCP servers, web tools and plugins. Data sent there is governed by the corresponding
provider's or plugin's policy.

## Issue reports

Public GitHub issues must not contain secrets, tokens or private data. If needed, contact
the author: maximus.makarov@mail.ru.
