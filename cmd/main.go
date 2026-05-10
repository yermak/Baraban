package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"log"
	"net/http"
	"os"
	"os/signal"
	"path/filepath"
	"syscall"
	"time"

	"baraban/internal/database"
	"baraban/internal/handler"
	"baraban/internal/repository/postgres"
)

func main() {
	if err := run(); err != nil {
		log.Printf("error: %v", err)
		os.Exit(1)
	}
}

func run() error {
	port := flag.String("port", "8080", "HTTP port to listen on")
	pgBin := flag.String("pgbin", "", "Path to pre-extracted Postgres binaries (default: <exe dir>/pgbin)")
	pgData := flag.String("pgdata", "", "Path to Postgres data directory (default: <exe dir>/pgdata)")
	flag.Parse()

	exeDir, err := executableDir()
	if err != nil {
		return fmt.Errorf("resolve executable dir: %w", err)
	}

	binPath := *pgBin
	if binPath == "" {
		binPath = filepath.Join(exeDir, "pgbin")
	}
	dataPath := *pgData
	if dataPath == "" {
		dataPath = filepath.Join(exeDir, "pgdata")
	}

	log.Printf("starting embedded postgres: bin=%s data=%s", binPath, dataPath)

	srv := database.NewServer(database.Config{
		BinariesPath: binPath,
		DataPath:     dataPath,
	})

	startCtx, startCancel := context.WithTimeout(context.Background(), 90*time.Second)
	defer startCancel()
	db, err := srv.Start(startCtx)
	if err != nil {
		return fmt.Errorf("start postgres: %w", err)
	}
	defer func() {
		if err := srv.Stop(); err != nil {
			log.Printf("stop postgres: %v", err)
		}
	}()

	if err := database.RunMigrations(db); err != nil {
		return fmt.Errorf("run migrations: %w", err)
	}

	repo := postgres.NewGameRepository(db)

	shutdownCh := make(chan struct{}, 1)

	mux := http.NewServeMux()
	mux.HandleFunc("POST /api/games/spin", handler.MakeSpinHandler(repo))
	mux.HandleFunc("POST /api/games/result", handler.MakeResultHandler(repo))
	mux.HandleFunc("GET /api/games", handler.MakeHistoryHandler(repo))
	mux.HandleFunc("POST /api/shutdown", func(w http.ResponseWriter, r *http.Request) {
		w.WriteHeader(http.StatusNoContent)
		select {
		case shutdownCh <- struct{}{}:
		default:
		}
	})

	distDir := filepath.Join(exeDir, "dist")
	mux.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		filePath := filepath.Join(distDir, r.URL.Path)

		if r.URL.Path == "/" || r.URL.Path == "" {
			w.Header().Set("Cache-Control", "no-cache, no-store, must-revalidate")
			http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
			return
		}

		if _, err := os.Stat(filePath); err == nil {
			http.ServeFile(w, r, filePath)
		} else {
			w.Header().Set("Cache-Control", "no-cache, no-store, must-revalidate")
			http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
		}
	})

	httpServer := &http.Server{
		Addr:    "127.0.0.1:" + *port,
		Handler: mux,
	}

	serverErrCh := make(chan error, 1)
	go func() {
		log.Printf("server listening on http://localhost:%s", *port)
		if err := httpServer.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
			serverErrCh <- err
		}
		close(serverErrCh)
	}()

	sigCh := make(chan os.Signal, 1)
	signal.Notify(sigCh, syscall.SIGINT, syscall.SIGTERM)

	var runErr error
	select {
	case err := <-serverErrCh:
		if err != nil {
			runErr = fmt.Errorf("http server: %w", err)
		}
	case sig := <-sigCh:
		log.Printf("received %s, shutting down", sig)
	case <-shutdownCh:
		log.Printf("received /api/shutdown, shutting down")
	}

	shutCtx, shutCancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer shutCancel()
	if err := httpServer.Shutdown(shutCtx); err != nil {
		log.Printf("http shutdown: %v", err)
	}

	return runErr
}

func executableDir() (string, error) {
	exe, err := os.Executable()
	if err != nil {
		return "", err
	}
	resolved, err := filepath.EvalSymlinks(exe)
	if err != nil {
		return "", fmt.Errorf("resolve symlinks: %w", err)
	}
	return filepath.Dir(resolved), nil
}
