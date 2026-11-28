.PHONY: build check format test clean

BIN_DIR := bin
BINARY := folio-verify
SRC := ./cmd/verify
GO ?= go
LDFLAGS := -s -w

build:
	$(GO) build -ldflags="$(LDFLAGS)" -o $(BIN_DIR)/$(BINARY) $(SRC)

check:
	@test -z "$$(gofmt -l ./cmd ./internal ./plugin)" || { gofmt -l ./cmd ./internal ./plugin; exit 1; }
	$(GO) vet ./...
	$(GO) test ./...

format:
	gofmt -w ./cmd ./internal ./plugin

test:
	$(GO) test ./...

clean:
	rm -rf $(BIN_DIR)
