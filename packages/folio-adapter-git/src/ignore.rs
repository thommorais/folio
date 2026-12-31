use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use folio_application::capture::IgnoredFiles;

#[derive(Default)]
pub struct GitIgnore {
    answers: RefCell<HashMap<PathBuf, bool>>,
    checkers: RefCell<HashMap<PathBuf, Checker>>,
}

impl IgnoredFiles for GitIgnore {
    fn is_ignored(&self, directory: &str, path: &str) -> bool {
        let Some((repository, path)) = locate(&Path::new(directory).join(path)) else {
            return false;
        };
        if let Some(answer) = self.answers.borrow().get(&path) {
            return *answer;
        }
        let answer = self.ask(&repository, &path).unwrap_or(true);
        self.answers.borrow_mut().insert(path, answer);
        answer
    }
}

impl GitIgnore {
    fn ask(&self, repository: &Path, path: &Path) -> std::io::Result<bool> {
        let mut checkers = self.checkers.borrow_mut();
        if !checkers.contains_key(repository) {
            checkers.insert(repository.to_path_buf(), Checker::start(repository)?);
        }
        let answer = checkers
            .get_mut(repository)
            .ok_or(std::io::ErrorKind::NotFound)?
            .ask(path);
        if answer.is_err() {
            checkers.remove(repository);
        }
        answer
    }
}

struct Checker {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Checker {
    fn start(repository: &Path) -> std::io::Result<Self> {
        let mut child = Command::new("git")
            .arg("-C")
            .arg(repository)
            .args([
                "check-ignore",
                "--stdin",
                "-z",
                "--verbose",
                "--non-matching",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let input = child.stdin.take();
        let output = child.stdout.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
        Ok(Self {
            child,
            input,
            output: BufReader::new(output),
        })
    }

    fn ask(&mut self, path: &Path) -> std::io::Result<bool> {
        let input = self.input.as_mut().ok_or(std::io::ErrorKind::BrokenPipe)?;
        input.write_all(path.as_os_str().as_encoded_bytes())?;
        input.write_all(&[0])?;
        input.flush()?;
        let mut fields = Vec::new();
        for _ in 0..4 {
            let mut field = Vec::new();
            self.output.read_until(0, &mut field)?;
            if field.pop() != Some(0) {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            fields.push(field);
        }
        let pattern = &fields[2];
        Ok(!pattern.is_empty() && !pattern.starts_with(b"!"))
    }
}

impl Drop for Checker {
    fn drop(&mut self) {
        self.input.take();
        let _ = self.child.wait();
    }
}

fn locate(path: &Path) -> Option<(PathBuf, PathBuf)> {
    if !path.is_absolute() {
        return None;
    }
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                clean.pop();
            }
            Component::CurDir => {}
            other => clean.push(other),
        }
    }
    let folder = clean.ancestors().skip(1).find(|folder| folder.is_dir())?;
    let real = folder.canonicalize().ok()?;
    let path = real.join(clean.strip_prefix(folder).ok()?);
    let repository = real
        .ancestors()
        .find(|folder| folder.join(".git").exists())?
        .to_path_buf();
    Some((repository, path))
}
