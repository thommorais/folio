module folio/verify

go 1.27.3

require (
	github.com/inconshreveable/mousetrap v1.1.0 // indirect
	github.com/spf13/pflag v1.0.9 // indirect
	go.yaml.in/yaml/v3 v3.0.5 // indirect
	golang.org/x/sys v0.48.0 // indirect
)

require (
	folio/verify-events v0.0.0
	github.com/spf13/cobra v1.10.2
	golang.org/x/term v0.46.0
)

replace folio/verify-events => ../../packages/verify-events
