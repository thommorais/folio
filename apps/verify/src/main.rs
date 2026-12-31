use std::io::{self, IsTerminal};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use folio_verify::cli::{Env, run};
use folio_verify::folio;
use folio_verify::llm::{Backend, Claude};
use folio_verify::runner::Cancel;
use folio_verify::setup;
use folio_verify::ui::{Browser, Playwright};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn interrupted(_: libc::c_int) {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

fn on_interrupt(cancel: Cancel) {
    let handler = interrupted as extern "C" fn(libc::c_int);
    unsafe {
        libc::signal(libc::SIGINT, handler as libc::sighandler_t);
    }
    thread::spawn(move || {
        while !INTERRUPTED.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(50));
        }
        cancel.cancel();
    });
}

fn main() {
    let cancel = Cancel::default();
    on_interrupt(cancel.clone());
    let mut env = Env {
        tty: io::stdout().is_terminal(),
        inner: std::env::var("FOLIO_VERIFY_INNER").as_deref() == Ok("1"),
        stdin: Box::new(io::stdin()),
        backend: Box::new(|dir: &Path| -> Box<dyn Backend> { Box::new(Claude::new(dir)) }),
        browser: Box::new(|tool_dir: &Path| -> Box<dyn Browser> {
            Box::new(Playwright {
                tool_dir: tool_dir.to_path_buf(),
            })
        }),
        cache_dir: dirs::cache_dir(),
        runs_dir: dirs::data_local_dir().map(|dir| dir.join("folio-verify").join("runs")),
        folio: Box::new(folio::exec),
        socket: verify_events::socket_path().map_err(|err| err.to_string()),
        plugin_dir: dirs::config_dir().map(|dir| dir.join("folio-verify").join("plugin")),
        settings: setup::settings_path().ok(),
        cancel,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = run(&args, &mut env, &mut io::stdout(), &mut io::stderr());
    std::process::exit(code);
}
