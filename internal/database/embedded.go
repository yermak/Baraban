package database

import (
	"context"
	"database/sql"
	"fmt"
	"net"
	"os"
	"time"

	embeddedpostgres "github.com/fergusstrange/embedded-postgres"
	_ "github.com/lib/pq"
)

const (
	dbUser     = "baraban"
	dbPassword = "baraban"
	dbName     = "baraban"
	pgVersion  = embeddedpostgres.V16

	pgStartTimeout = 45 * time.Second // budget for postgres to write pidfile and open socket
	dbPingTimeout  = 30 * time.Second // budget for first successful TCP round-trip
)

// Config configures the embedded Postgres server.
type Config struct {
	// BinariesPath points to a pre-extracted Postgres install tree.
	// When empty, embedded-postgres uses its own cache directory (~/AppData/...)
	// and downloads binaries on first run.
	BinariesPath string

	// DataPath is the cluster data directory. initdb runs here on first start.
	DataPath string
}

// Server owns an embedded Postgres process and its sql.DB handle.
// Server is not safe for concurrent use.
type Server struct {
	cfg     Config
	pg      *embeddedpostgres.EmbeddedPostgres
	db      *sql.DB
	started bool
}

// NewServer constructs a Server. Call Start to actually launch Postgres.
func NewServer(cfg Config) *Server {
	return &Server{cfg: cfg}
}

// Start initializes the data dir if needed, launches Postgres, and returns
// an open *sql.DB connected to the database.
func (s *Server) Start(ctx context.Context) (*sql.DB, error) {
	if s.started {
		return s.db, nil
	}

	port, err := pickFreePort()
	if err != nil {
		return nil, fmt.Errorf("pick port: %w", err)
	}

	// runtimePath holds extracted binaries and temp files (e.g. pwfile).
	// It must be separate from DataPath because the library removes runtimePath
	// on every start, and cleanDataDirectoryAndInit removes dataPath before
	// writing pwfile to runtimePath — if they're the same directory the write fails.
	runtimePath := s.cfg.DataPath + "-runtime"

	if err := os.MkdirAll(s.cfg.DataPath, 0o755); err != nil {
		return nil, fmt.Errorf("create data dir: %w", err)
	}

	pgCfg := embeddedpostgres.DefaultConfig().
		Username(dbUser).
		Password(dbPassword).
		Database(dbName).
		Version(pgVersion).
		Port(port).
		DataPath(s.cfg.DataPath).
		RuntimePath(runtimePath).
		StartTimeout(pgStartTimeout)

	if s.cfg.BinariesPath != "" {
		pgCfg = pgCfg.BinariesPath(s.cfg.BinariesPath)
	}

	s.pg = embeddedpostgres.NewDatabase(pgCfg)
	if err := s.pg.Start(); err != nil {
		return nil, fmt.Errorf("start postgres: %w", err)
	}

	dsn := fmt.Sprintf(
		"host=127.0.0.1 port=%d user=%s password=%s dbname=%s sslmode=disable",
		port, dbUser, dbPassword, dbName,
	)
	db, err := sql.Open("postgres", dsn)
	if err != nil {
		_ = s.pg.Stop()
		return nil, fmt.Errorf("open db: %w", err)
	}

	pingCtx, cancel := context.WithTimeout(ctx, dbPingTimeout)
	defer cancel()
	if err := db.PingContext(pingCtx); err != nil {
		_ = db.Close()
		_ = s.pg.Stop()
		return nil, fmt.Errorf("ping db: %w", err)
	}

	s.db = db
	s.started = true
	return db, nil
}

// Stop closes the DB handle and stops Postgres. Safe to call multiple times.
func (s *Server) Stop() error {
	if !s.started {
		return nil
	}
	s.started = false

	if s.db != nil {
		_ = s.db.Close()
		s.db = nil
	}
	if s.pg != nil {
		if err := s.pg.Stop(); err != nil {
			return fmt.Errorf("stop postgres: %w", err)
		}
	}
	return nil
}

func pickFreePort() (uint32, error) {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return 0, err
	}
	defer l.Close()
	return uint32(l.Addr().(*net.TCPAddr).Port), nil
}
