package main

import (
	"baraban/internal/handler"
	"log"
	"net/http"
	"os"
	"path/filepath"
)

func main() {
	// Register API handlers
	http.HandleFunc("POST /api/games/spin", handler.SpinHandler)
	http.HandleFunc("POST /api/games/result", handler.MakeResultHandler(nil))

	// Serve frontend from dist directory
	distDir := filepath.Join(".", "dist")

	// Serve index.html for SPA routing
	http.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path == "/" {
			http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
		} else {
			filePath := filepath.Join(distDir, r.URL.Path)

			// Check if file exists
			if _, err := os.Stat(filePath); err == nil {
				http.ServeFile(w, r, filePath)
			} else {
				// Serve index.html for SPA routing
				http.ServeFile(w, r, filepath.Join(distDir, "index.html"))
			}
		}
	})

	log.Println("Server starting on http://localhost:8080")
	if err := http.ListenAndServe(":8080", nil); err != nil {
		log.Fatal(err)
	}
}
