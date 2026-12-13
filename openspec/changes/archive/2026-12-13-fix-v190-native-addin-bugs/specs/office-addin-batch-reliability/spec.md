# Spec Delta

## ADDED Requirements

### Requirement: WPS Writer reloads rotated bridge tokens on HTTP 401/403 without restart
When the per-user `bridge.token` is rotated and the local bridge restarts while WPS Writer is open on Windows or Linux, the WPS Writer add-in SHALL reload the updated token on HTTP `401`/`403` and retry the bridge request automatically so conversion succeeds without restarting WPS Writer.

#### Scenario: Rotate bridge.token while WPS Writer is open on Windows
- **WHEN** `bridge.token` is replaced with a new valid token and `eqntide-cli.exe` restarts while WPS Writer on Windows already has the previous token cached in memory
- **THEN** invoking Toggle LaTeX retries with the newly reloaded token after HTTP `401`
- **AND** converts the selected formula without restarting WPS Writer
