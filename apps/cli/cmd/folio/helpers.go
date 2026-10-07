package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"reflect"
	"strings"

	"github.com/spf13/cobra"

	"folio/cli/internal/config"
)

var errProjectRequired = errors.New(
	`no project: pass --project <client/domain/slug>, bind this directory with: folio use <project> --here, or select one in this shell with: eval "$(folio use <project>)"`,
)

func resolveProject() (string, error) {
	if project := config.Project(flagProject); project != "" {
		return project, nil
	}
	return "", errProjectRequired
}

// noteIfPaged warns when a list came back exactly the size it asked for, or
// exactly the server's default page when nothing was asked. No list endpoint
// returns a total, so a full page is the only signal that rows were left
// behind, and without this a caller reads a truncated page as the whole set.
// stderr keeps it out of a pipe. A --json caller who passed --limit chose the
// page, but one who passed nothing is reading the server's default of 50 and
// would take it for the whole set, so that warning stays on.
func noteIfPaged(rows, limit int) {
	if rows == 0 {
		return
	}
	switch {
	case limit > 0 && rows >= limit && !flagJSON:
		fmt.Fprintf(os.Stderr, "folio: %d rows is the --limit, so there may be more; raise it or pass --offset %d\n", rows, rows)
	case limit == 0 && rows >= defaultPageSize:
		fmt.Fprintf(os.Stderr, "folio: %d rows is the default page, so there may be more; pass --limit or --offset %d\n", rows, rows)
	}
}

// Mirrors the server's clamp (services/issue_scope.go:13).
const defaultPageSize = 50

func setIf(target **string, value string) {
	if value != "" {
		v := value
		*target = &v
	}
}

// The update commands read the flag as passed rather than as non-empty, so
// --body "" clears a field instead of being taken for an unset flag. Create
// keeps setIf, where empty means the server's default.
func setFlag(cmd *cobra.Command, name string, target **string, value string) {
	if cmd.Flags().Changed(name) {
		v := value
		*target = &v
	}
}

func setTagsFlag(cmd *cobra.Command, target **[]string, value string) error {
	if !cmd.Flags().Changed("tags") {
		return nil
	}
	if strings.TrimSpace(value) == "" {
		empty := []string{}
		*target = &empty
		return nil
	}
	return setTags(target, value)
}

func setListFlag(cmd *cobra.Command, name string, target **[]string, value string) {
	if !cmd.Flags().Changed(name) {
		return
	}
	if value == "" {
		empty := []string{}
		*target = &empty
		return
	}
	setList(target, value)
}

func setTags(target **[]string, value string) error {
	if value == "" {
		return nil
	}
	tags, err := parseTags(value)
	if err != nil {
		return err
	}
	*target = &tags
	return nil
}

func encode(value any) error {
	if v := reflect.ValueOf(value); v.Kind() == reflect.Slice && v.IsNil() {
		value = []any{}
	}

	encoder := json.NewEncoder(os.Stdout)
	encoder.SetIndent("", "  ")
	return encoder.Encode(value)
}
