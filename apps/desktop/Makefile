.PHONY: build bundle run watch gallery check format test clean

BIN_DIR := bin
BINARY := folio-desktop
SRC := ./cmd/folio-desktop
GO ?= go
LDFLAGS := -s -w

build:
	$(GO) build -ldflags="$(LDFLAGS)" -o $(BIN_DIR)/$(BINARY) $(SRC)

bundle: build
	sh scripts/bundle-macos.sh

run:
	$(GO) run $(SRC)

watch:
	air

gallery:
	$(GO) run ./cmd/kit-gallery

check:
	gofmt -l ./cmd ./internal
	$(GO) vet ./...
	$(GO) test ./...

format:
	gofmt -w ./cmd ./internal

test:
	$(GO) test ./...

clean:
	rm -rf $(BIN_DIR)
