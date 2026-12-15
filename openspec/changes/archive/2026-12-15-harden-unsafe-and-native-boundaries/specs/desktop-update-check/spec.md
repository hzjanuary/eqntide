# Spec Delta

## ADDED Requirements

### Requirement: Windows elevated update launch resolves verified PowerShell path
When launching elevated NSIS self-updates on Windows via `-Verb RunAs`, the desktop updater SHALL resolve PowerShell exclusively from the verified absolute `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe` path and SHALL refuse to search `PATH` or the current working directory if `SystemRoot` is missing, relative, or does not contain the executable.

#### Scenario: Valid absolute SystemRoot resolves Windows PowerShell executable
- **WHEN** `SystemRoot` is an absolute path containing `System32\WindowsPowerShell\v1.0\powershell.exe`
- **THEN** the Windows updater invokes that verified absolute executable path with `-EncodedCommand` and `CREATE_NO_WINDOW`

#### Scenario: Missing or relative SystemRoot aborts elevation without PATH fallback
- **WHEN** `SystemRoot` is unset, relative, or lacks `System32\WindowsPowerShell\v1.0\powershell.exe`
- **THEN** the Windows updater returns an error without invoking bare `powershell.exe` from `PATH` or the current working directory
