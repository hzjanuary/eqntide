# Spec Delta

## ADDED Requirements

### Requirement: Host capability inspection enforces bridge authentication and verified system binary paths
The `GET /host/capabilities` endpoint SHALL enforce loopback `Host`/`Origin` and `X-EqnTide-Token` authentication and SHALL NOT expose host software details on `/health`. On Windows, registry probing SHALL invoke only the verified absolute `%SystemRoot%\System32\reg.exe` path with a hidden window and SHALL NOT search `PATH` or the current working directory.

#### Scenario: Unauthenticated host capability request is rejected
- **WHEN** a client requests `GET /host/capabilities` without a valid per-user `X-EqnTide-Token`
- **THEN** the bridge MUST reject the request with HTTP `401`

#### Scenario: Windows registry probe ignores untrusted binaries in working directory or PATH
- **WHEN** the bridge evaluates `mathtype_ole_installed` on Windows
- **THEN** it resolves `reg.exe` strictly under verified absolute `%SystemRoot%\System32\reg.exe` and never executes a `reg.exe` placed in the working directory or an untrusted `PATH` entry
