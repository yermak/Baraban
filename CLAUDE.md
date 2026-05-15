# Baraban — Environment notes for Claude

## Platform

- **OS:** Windows 11
- **Shell:** PowerShell 7.6.1 (`pwsh`). **Not bash.** Prefer the `PowerShell` tool over `Bash` for any shell command.
  - Use `$env:VAR = 'x'` (not `export VAR=x`).
  - Use `$null` (not `/dev/null`).
  - Pipeline chain operators `&&` / `||` are available in pwsh 7+.
  - Bash-style PowerShell commands (e.g. `$env:PATH = "..."`) fail when sent through the Bash tool — they get parsed as bash. Use the PowerShell tool.

## Toolchain

- **Go:** 1.26.0 at `C:\Programs\Go\go1.25.1\bin\go.exe`. `GOPATH=C:\Users\Yermak\go`.
- **gopls:** installed at `C:\Users\Yermak\go\bin\gopls.exe` (required by Serena's Go LSP). `C:\Users\Yermak\go\bin` is on the User PATH.
- **Node:** v24.
- **Electron build:** `npm run electron:build` → `electron-builder --win` produces NSIS + portable in `release/`. App icon source: `build/icon.ico` (regenerate with `build\make-icon.ps1`).

## Serena

- Project is indexed. Re-run `serena project index` after large refactors.
- Languages configured: `go`, `typescript`.
