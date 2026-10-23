package skills

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
)

func Install(source fs.FS, folioDir, agentDir string) error {
	home := filepath.Join(folioDir, "skills")
	if err := writeMissing(source, home); err != nil {
		return err
	}

	if _, err := os.Stat(agentDir); errors.Is(err, fs.ErrNotExist) {
		return nil
	} else if err != nil {
		return err
	}

	entries, err := fs.ReadDir(source, ".")
	if err != nil {
		return err
	}
	links := filepath.Join(agentDir, "skills")
	for _, entry := range entries {
		if !entry.IsDir() {
			continue
		}
		if err := linkMissing(filepath.Join(home, entry.Name()), filepath.Join(links, entry.Name())); err != nil {
			return err
		}
	}
	return nil
}

func writeMissing(source fs.FS, dest string) error {
	return fs.WalkDir(source, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		target := filepath.Join(dest, filepath.FromSlash(path))
		if _, err := os.Lstat(target); err == nil {
			return nil
		} else if !errors.Is(err, fs.ErrNotExist) {
			return err
		}
		data, err := fs.ReadFile(source, path)
		if err != nil {
			return err
		}
		if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
			return err
		}
		return os.WriteFile(target, data, 0o644)
	})
}

func linkMissing(target, link string) error {
	if _, err := os.Lstat(link); err == nil {
		return nil
	} else if !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(link), 0o755); err != nil {
		return err
	}
	return os.Symlink(target, link)
}
