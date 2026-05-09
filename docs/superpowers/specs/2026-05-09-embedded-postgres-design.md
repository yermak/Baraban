# Embedded PostgreSQL — Design

**Status:** Approved (2026-05-09)
**Replaces:** browser localStorage persistence introduced in commit `4a52244` (v1.2.0).

## Goal

Replace browser-localStorage game history with a PostgreSQL database that ships embedded inside the app. No external Postgres instance is ever required. The app must run fully offline on first launch.

## Constraints

- Postgres binaries must be bundled in the installer (no first-run network).
- When the Electron app runs **directly** (portable `.exe`, `npm run electron:dev`), the Postgres data directory lives **next to the binary**.
- When the Electron app runs from the **NSIS installer**, the data directory lives in `%APPDATA%\Baraban\pgdata`.
- Existing localStorage history is **dropped**, not migrated. v1.3.0 starts users with an empty history.
- History endpoint returns **all** games (no client- or server-side cap).

## Architecture

### Process model

```
┌────────────────────────────┐
│  Electron main process     │
│  (electron/main.cjs)       │
└──────────────┬─────────────┘
               │ spawn server.exe
               │   -port <free>
               │   -pgdata <path>     (only when packaged)
               ▼
┌─────────────────────────────────────────┐
│  Go server (server.exe)                 │
│  ┌───────────────────────────────────┐  │
│  │ embedded-postgres                 │  │
│  │   binaries: <pgbin>               │  │
│  │   data:     <pgdata>              │  │
│  │   port:     random free port      │  │
│  └────────────┬──────────────────────┘  │
│               │ libpq                   │
│  ┌────────────▼──────────────────────┐  │
│  │ HTTP handlers                     │  │
│  │   POST /api/games/spin            │  │
│  │   POST /api/games/result          │  │
│  │   GET  /api/games  (history)      │  │
│  └───────────────────────────────────┘  │
└─────────────────────────────────────────┘
```

The Go server owns the Postgres lifecycle. Electron only spawns/kills `server.exe`. This keeps install vs. portable parity simple — Electron behaves the same in both modes apart from passing `-pgdata`.

### Library

[`fergusstrange/embedded-postgres`](https://github.com/fergusstrange/embedded-postgres) (MIT). Configured with `BinariesPath` pointing at the pre-extracted Postgres tree, so the library never touches the network.

### Filesystem layout

At runtime, next to `server.exe`:

```
<binary dir>/
  server.exe
  pgbin/             ← bundled, pre-extracted postgres install (initdb, postgres, pg_ctl, share/, lib/)
  pgdata/            ← created on first run (dev / portable mode only; installed mode points elsewhere)
  dist/              ← (existing) compiled frontend
```

In packaged Electron the binary dir is `process.resourcesPath`, so `pgbin/` ships as `resources/pgbin/`. `electron-builder` is configured with `extraResources: { from: "pgbin", to: "pgbin" }`.

### Path resolution in `server.exe`

Two new flags, both default to next-to-binary:

| Flag         | Default                              | Purpose                                  |
|--------------|--------------------------------------|------------------------------------------|
| `-pgbin`     | `<exe dir>/pgbin`                    | Path to pre-extracted postgres install   |
| `-pgdata`    | `<exe dir>/pgdata`                   | Path to postgres data directory          |

`electron/main.cjs` overrides `-pgdata` only when `app.isPackaged` is true, passing `path.join(app.getPath('appData'), 'Baraban', 'pgdata')`.

### Skip semantics

A "skipped" game (player generated teams but didn't play) is recorded as:
- `status = 'completed'`
- `winning_team = NULL`

The existing schema's `winning_team INT CHECK (winning_team IN (1,2) OR winning_team IS NULL)` already permits this. **No schema migration is needed for skip support**, but we add an index (below).

## Components

### Backend (Go)

**`cmd/main.go` (rewrite):**
- Parse flags: `-port`, `-pgbin`, `-pgdata`.
- Start embedded postgres → open `*sql.DB` → run migrations.
- Wire `postgres.NewGameRepository(db)` into all three handlers.
- Install SIGINT/SIGTERM handler and an HTTP shutdown channel; either trigger gracefully shuts down HTTP, then `embeddedPg.Stop()` runs via `defer`.
- On any startup failure: log to stderr and `os.Exit(1)` so the Electron startup-error dialog fires.

**`internal/database/embedded.go` (new):**
```go
type Server struct { /* wraps embedded-postgres */ }
func NewServer(binPath, dataPath string) *Server
func (s *Server) Start(ctx context.Context) (*sql.DB, error)
func (s *Server) Stop() error
```
Uses a fixed username/password/database name (`baraban` / `baraban` / `baraban`). The DB only ever listens on `127.0.0.1` and is only reached by the local server, so credentials are not a security boundary.

**`internal/database/migration.go`:**
- Existing `CreateGamesTable` and `CreateGamePlayersTable` stay.
- Add: `CREATE INDEX IF NOT EXISTS games_created_at_idx ON games (created_at DESC)`.
- `RunMigrations` is idempotent (already uses `IF NOT EXISTS`).

**`internal/repository/postgres/game.go`:**
- Existing `CreateGame`, `GetGame`, `UpdateGameResult` stay.
- Add `ListGames() ([]*domain.Game, error)` — returns all games ordered by `created_at DESC`, with players eagerly joined. One round trip via JOIN, grouped client-side.

**`internal/handler/game.go`:**
- `MakeResultHandler(repo)` — actually use `repo.UpdateGameResult` instead of returning a stub success.
- `MakeSpinHandler(repo)` — new constructor; spin handler now persists the draft via `repo.CreateGame` before responding.
- `MakeHistoryHandler(repo)` — new, serves `GET /api/games`. Maps `[]*domain.Game` to a `HistoryResponse` shape matching the frontend's existing `HistoryEntry`.
- `domain.ResultRequest.WinningTeam` becomes `*int` (so `null` means "skip"). Validation: must be `nil`, `1`, or `2`.

### Frontend (TypeScript/React)

**`src/api/client.ts`:**
- Remove `getHistory` and `saveHistoryEntry` (localStorage versions).
- Add `async fetchHistory(): Promise<HistoryEntry[]>` calling `GET /api/games`.
- `recordResult` already accepts `winningTeam`; allow `null` and forward as JSON `null`.

**`src/App.tsx`:**
- Replace `useState(() => getHistory())` with `useState<HistoryEntry[]>([])` plus a `useEffect` that calls `fetchHistory()` on mount and re-fetches after each `handleResult`.
- Show a simple "Loading…" or empty state while the fetch is in flight (acceptable to render the existing empty state).

**`src/components/GameHistory.tsx`** — no changes; props shape unchanged.

### Electron

**`electron/main.cjs`:**
- When `app.isPackaged`: ensure `<appData>/Baraban/` exists (create with `fs.mkdirSync({recursive: true})`), then append `-pgdata <appData>/Baraban/pgdata` to the spawn args. Electron creates the parent dir; the Go server (via embedded-postgres' `initdb`) creates `pgdata/` itself on first run.
- On `window-all-closed`, POST to a new `/api/shutdown` endpoint and await the server's `exit` event. Force-kill after 5 s. We use an HTTP shutdown rather than a signal because Node's `child_process.kill('SIGTERM')` on Windows is `TerminateProcess` — a force kill, not a graceful signal — which would orphan the Postgres child process and leave the data dir locked.

### Build

**`build.ps1`:**
- New step `Ensure-PostgresBinaries`: if `pgbin/` is absent or empty, download the zonkyio Maven artifact (`embedded-postgres-binaries-windows-amd64-<VERSION>.jar`), unzip → extract the inner `postgres-windows-x86_64.txz` → expand into `pgbin/`. Skip if `pgbin/initdb.exe` already exists. Pin a specific Postgres major version (17.x at design time) in a script-level constant.

**`package.json`:**
- `build.extraResources` adds `{ "from": "pgbin", "to": "pgbin" }`.
- `build.files` does **not** need pgbin (extraResources is separate).

## Data flow

```
Spin
  Frontend POST /api/games/spin { players, maps, previousTeams? }
    → usecase.GenerateGame
    → repo.CreateGame  (status='draft')
    → response { gameId, teams, map, timestamp }

Result (1, 2, or null)
  Frontend POST /api/games/result { gameId, winningTeam: 1|2|null }
    → repo.UpdateGameResult(id, *int)
    → response { success: true }

History view
  Frontend GET /api/games
    → repo.ListGames
    → response HistoryEntry[]  (newest first)
```

## Error handling

| Failure                                  | Behavior                                                  |
|------------------------------------------|-----------------------------------------------------------|
| `pgbin/` missing or corrupt              | server logs, exits 1 → Electron shows "Startup failed"    |
| `pgdata/` corrupt or unreadable          | server logs, exits 1 → Electron shows "Startup failed"    |
| Data dir locked (second instance)        | server logs, exits 1 → Electron shows "Startup failed"    |
| Postgres dies mid-session                | next request returns HTTP 500; user sees error toast      |
| HTTP request decode/validation error     | HTTP 400                                                  |
| Repo error during request                | HTTP 500 with error message in body                       |

No retry logic; no localStorage fallback; no automatic data-dir repair. Single-user desktop app — loud failures are preferable to silent data loss.

## Concurrency / multi-instance

Postgres acquires a lock on its data directory. If a user starts a second instance while one is running, the second `server.exe` fails to start postgres and exits. We document this in the README; we do not add explicit singleton enforcement in Electron.

## Testing

- **Unit tests** — `internal/usecase`, `internal/domain` are unchanged and keep passing.
- **Repository integration tests** — `internal/repository/postgres/game_test.go` is currently fully skipped. Switch it to a `TestMain` that boots `embedded-postgres` against a temp directory, runs migrations, and tears down. Each test runs in its own transaction or a fresh game ID. Adds ~3s to `go test ./...`; acceptable.
- **Handler tests** — keep using an in-memory mock repo (no DB). Update fixtures so handlers receive the repo from the new `Make*Handler(repo)` constructors.
- **Frontend tests** — none today; none added.
- **Manual smoke test post-build** — install the NSIS package, generate a game, restart the app, confirm history persists; uninstall and confirm `%APPDATA%\Baraban\pgdata` is preserved.

## Out of scope

- Migrating existing localStorage history into postgres.
- Backup/restore UI.
- Multi-user or cloud sync.
- macOS / Linux installer support (today's build is Windows-only).
- Per-user instance discovery / singleton enforcement at the Electron layer.
