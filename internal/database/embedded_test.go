package database

import (
	"context"
	"path/filepath"
	"testing"
	"time"
)

func TestEmbeddedServerStartStop(t *testing.T) {
	if testing.Short() {
		t.Skip("skipping embedded-postgres test in -short mode")
	}

	tempDir := t.TempDir()
	dataPath := filepath.Join(tempDir, "pgdata")

	srv := NewServer(Config{
		BinariesPath: "", // empty -> library uses its own cache (downloads on first run)
		DataPath:     dataPath,
	})

	ctx, cancel := context.WithTimeout(context.Background(), 60*time.Second)
	defer cancel()

	db, err := srv.Start(ctx)
	if err != nil {
		t.Fatalf("Start() error = %v", err)
	}

	if err := db.Ping(); err != nil {
		t.Fatalf("Ping() error = %v", err)
	}

	if err := srv.Stop(); err != nil {
		t.Fatalf("Stop() error = %v", err)
	}
}

func TestStopWithoutStart(t *testing.T) {
	srv := NewServer(Config{DataPath: t.TempDir()})
	if err := srv.Stop(); err != nil {
		t.Fatalf("Stop on unstarted server: %v", err)
	}
}
