package setup

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

const pluginDirsKey = "CLAUDE_CODE_PLUGIN_DIRS"

func Write(files fs.FS, dest string) error {
	if err := os.RemoveAll(dest); err != nil {
		return err
	}
	return fs.WalkDir(files, ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || strings.HasSuffix(path, ".go") {
			return err
		}
		data, err := fs.ReadFile(files, path)
		if err != nil {
			return err
		}
		target := filepath.Join(dest, filepath.FromSlash(path))
		if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
			return err
		}
		mode := fs.FileMode(0o644)
		if strings.HasSuffix(path, ".sh") {
			mode = 0o755
		}
		return os.WriteFile(target, data, mode)
	})
}

func SettingsPath() (string, error) {
	if dir := os.Getenv("CLAUDE_CONFIG_DIR"); dir != "" {
		return filepath.Join(dir, "settings.json"), nil
	}
	home, err := os.UserHomeDir()
	if err != nil {
		return "", err
	}
	return filepath.Join(home, ".claude", "settings.json"), nil
}

type field struct {
	key   string
	value json.RawMessage
}

func Register(path, dir string) (bool, error) {
	raw, err := os.ReadFile(path)
	if err != nil && !errors.Is(err, os.ErrNotExist) {
		return false, err
	}
	if len(bytes.TrimSpace(raw)) == 0 {
		raw = []byte("{}")
	}
	root, err := object(raw)
	if err != nil {
		return false, fmt.Errorf("%s: %w", path, err)
	}
	envAt := slices.IndexFunc(root, func(f field) bool { return f.key == "env" })
	var env []field
	if envAt >= 0 {
		if env, err = object(root[envAt].value); err != nil {
			return false, fmt.Errorf("%s: env: %w", path, err)
		}
	}
	dirsAt := slices.IndexFunc(env, func(f field) bool { return f.key == pluginDirsKey })
	var dirs []string
	if dirsAt >= 0 {
		var current string
		if err := json.Unmarshal(env[dirsAt].value, &current); err != nil {
			return false, fmt.Errorf("%s: env.%s must be a string", path, pluginDirsKey)
		}
		dirs = filepath.SplitList(current)
	}
	if slices.Contains(dirs, dir) {
		return false, nil
	}
	value, _ := json.Marshal(strings.Join(append(dirs, dir), string(os.PathListSeparator)))
	if dirsAt >= 0 {
		env[dirsAt].value = value
	} else {
		env = append(env, field{pluginDirsKey, value})
	}
	if envAt >= 0 {
		root[envAt].value = encode(env)
	} else {
		root = append(root, field{"env", encode(env)})
	}
	var out bytes.Buffer
	if err := json.Indent(&out, encode(root), "", "  "); err != nil {
		return false, err
	}
	out.WriteByte('\n')
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return false, err
	}
	tmp := path + ".folio-verify.tmp"
	if err := os.WriteFile(tmp, out.Bytes(), 0o644); err != nil {
		return false, err
	}
	return true, os.Rename(tmp, path)
}

func object(raw []byte) ([]field, error) {
	dec := json.NewDecoder(bytes.NewReader(raw))
	if tok, err := dec.Token(); err != nil || tok != json.Delim('{') {
		return nil, errors.New("not a JSON object")
	}
	var fields []field
	for dec.More() {
		tok, err := dec.Token()
		if err != nil {
			return nil, err
		}
		key, _ := tok.(string)
		var value json.RawMessage
		if err := dec.Decode(&value); err != nil {
			return nil, err
		}
		fields = append(fields, field{key, value})
	}
	if _, err := dec.Token(); err != nil {
		return nil, err
	}
	return fields, nil
}

func encode(fields []field) json.RawMessage {
	var b bytes.Buffer
	b.WriteByte('{')
	for i, f := range fields {
		if i > 0 {
			b.WriteByte(',')
		}
		key, _ := json.Marshal(f.key)
		b.Write(key)
		b.WriteByte(':')
		b.Write(f.value)
	}
	b.WriteByte('}')
	return b.Bytes()
}
