//go:build !unix

package runner

import "os/exec"

func Isolate(*exec.Cmd) {}
