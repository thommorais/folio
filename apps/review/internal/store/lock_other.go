//go:build !unix

package store

import (
	"errors"
	"os"
)

func lock(*os.File, bool) error {
	return errors.New("folio-review stores reviews only on unix systems")
}

func unlock(*os.File) error { return nil }
