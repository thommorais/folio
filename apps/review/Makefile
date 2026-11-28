.PHONY: build check format test clean

BIN_DIR := bin
BINARY := folio-review
SRC := ./cmd/review
GO ?= go
LDFLAGS := -s -w

build:
	$(GO) build -ldflags="$(LDFLAGS)" -o $(BIN_DIR)/$(BINARY) $(SRC)

check:
	@test -z "$$(gofmt -l .)" || { gofmt -l .; exit 1; }
	$(GO) vet ./...
	$(GO) test ./...

format:
	gofmt -w .

test:
	$(GO) test ./...

clean:
	rm -rf $(BIN_DIR)
