use std::collections::VecDeque;
use std::io::Read;

pub const MAX_CAPTURE: usize = 32 << 20;
pub const MAX_LOG: usize = 4 << 20;

#[derive(Debug)]
pub struct Capture {
    half: usize,
    start: Vec<u8>,
    end: VecDeque<u8>,
    left_out: usize,
}

impl Default for Capture {
    fn default() -> Self {
        Self::new(MAX_CAPTURE)
    }
}

impl Capture {
    pub fn new(limit: usize) -> Self {
        Self {
            half: limit / 2,
            start: Vec::new(),
            end: VecDeque::new(),
            left_out: 0,
        }
    }

    pub fn push(&mut self, bytes: &[u8]) {
        let free = self.half - self.start.len();
        let (start, rest) = bytes.split_at(free.min(bytes.len()));
        self.start.extend_from_slice(start);
        let skipped = rest.len().saturating_sub(self.half);
        let rest = &rest[skipped..];
        let removed = (self.end.len() + rest.len()).saturating_sub(self.half);
        self.end.drain(..removed);
        self.end.extend(rest);
        self.left_out += skipped + removed;
    }

    pub fn held(&self) -> usize {
        self.start.len() + self.end.len()
    }

    pub fn left_out(&self) -> usize {
        self.left_out
    }

    pub fn text(&self) -> String {
        let mut bytes = Vec::with_capacity(self.held() + 64);
        bytes.extend_from_slice(&self.start);
        if self.left_out > 0 {
            bytes.extend_from_slice(mark(self.left_out).as_bytes());
        }
        let (first, second) = self.end.as_slices();
        bytes.extend_from_slice(first);
        bytes.extend_from_slice(second);
        String::from_utf8(bytes)
            .unwrap_or_else(|err| String::from_utf8_lossy(err.as_bytes()).into_owned())
    }
}

pub fn shorten(text: String, limit: usize) -> String {
    if text.len() <= limit {
        return text;
    }
    let start = text.floor_char_boundary(limit / 2);
    let end = text.ceil_char_boundary(text.len() - limit / 2);
    format!("{}{}{}", &text[..start], mark(end - start), &text[end..])
}

fn mark(left_out: usize) -> String {
    format!("\n… {left_out} bytes left out …\n")
}

pub fn read(mut reader: impl Read, mut push: impl FnMut(&[u8])) {
    let mut chunk = [0u8; 8192];
    while let Ok(n) = reader.read(&mut chunk) {
        if n == 0 {
            break;
        }
        push(&chunk[..n]);
    }
}
