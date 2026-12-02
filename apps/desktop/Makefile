.PHONY: build bundle run dev watch bindings frontend dist check format test clean

BIN_DIR := bin
BINARY := folio-desktop
SRC := ./cmd/folio-desktop
GO ?= go
LDFLAGS := -s -w
WAILS := $(GO) run github.com/wailsapp/wails/v3/cmd/wails3@v3.0.0
VITE_PORT ?= 9245

ifeq ($(shell uname -s),Darwin)
export CGO_CFLAGS := -mmacosx-version-min=13.0
export CGO_LDFLAGS := -mmacosx-version-min=13.0
export MACOSX_DEPLOYMENT_TARGET := 13.0
endif

build: frontend
	$(GO) build -tags production -ldflags="$(LDFLAGS)" -o $(BIN_DIR)/$(BINARY) $(SRC)

bundle: build
	sh scripts/bundle-macos.sh

run: frontend
	$(GO) run -tags production $(SRC)

dev: dist
	trap 'kill 0' EXIT; WAILS_VITE_PORT=$(VITE_PORT) pnpm exec vite & FRONTEND_DEVSERVER_URL=http://127.0.0.1:$(VITE_PORT) air

bindings: dist
	$(WAILS) generate bindings -ts -silent -d frontend/bindings $(SRC)

frontend: bindings
	pnpm exec vite build

dist:
	@test -n "$$(ls -A frontend/dist 2>/dev/null)" || { mkdir -p frontend/dist && touch frontend/dist/.keep; }

check: dist
	gofmt -l ./cmd ./internal
	$(GO) vet ./...
	$(GO) test ./...

format:
	gofmt -w ./cmd ./internal

test: dist
	$(GO) test ./...
	pnpm exec vitest run

clean:
	rm -rf $(BIN_DIR) frontend/dist
