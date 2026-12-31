use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use chrono::TimeZone;
use folio_verify::runner::Cancel;
use folio_verify::ui::{
    Browser, CaptureError, CaptureRequest, Options, Page, run, screenshot_path,
};
use verify_events::Status;

fn free_addr() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().to_string()
}

fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for mut conn in listener.incoming().flatten() {
            let mut buf = [0u8; 1024];
            let _ = conn.read(&mut buf);
            let _ = conn.write_all(b"HTTP/1.0 200 OK\r\nContent-Length: 0\r\n\r\n");
        }
    });
    format!("http://{addr}/")
}

#[derive(Default)]
struct FakeBrowser {
    page: Page,
    fail: Option<CaptureError>,
    calls: Mutex<Vec<String>>,
}

impl Browser for FakeBrowser {
    fn capture(&self, req: &CaptureRequest, _: &Cancel) -> Result<Page, CaptureError> {
        self.calls.lock().unwrap().push(req.url.clone());
        if let Some(err) = &self.fail {
            return Err(err.clone());
        }
        fs::write(&req.screenshot, "png").map_err(|e| CaptureError::Failed(e.to_string()))?;
        Ok(self.page.clone())
    }
}

struct Fixture {
    _repo: tempfile::TempDir,
    _shots: tempfile::TempDir,
    repo: PathBuf,
    screenshot: PathBuf,
}

fn fixture() -> Fixture {
    let repo = tempfile::tempdir().unwrap();
    let shots = tempfile::tempdir().unwrap();
    Fixture {
        repo: repo.path().to_path_buf(),
        screenshot: shots.path().join("shots/shot.png"),
        _repo: repo,
        _shots: shots,
    }
}

fn options<'a>(
    f: &Fixture,
    url: &str,
    browser: &'a dyn Browser,
    dev_server: &[&str],
) -> Options<'a> {
    Options {
        repo: f.repo.clone(),
        dev_server: dev_server.iter().map(|arg| arg.to_string()).collect(),
        url: url.into(),
        screenshot: f.screenshot.clone(),
        timeout: Duration::from_secs(10),
        browser,
    }
}

fn page(status: i64) -> Page {
    Page {
        status,
        ..Page::default()
    }
}

fn has_python() -> bool {
    Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn starts_the_dev_server_and_captures_the_page() {
    if !has_python() {
        eprintln!("python3 is not installed, so the dev server test did not run");
        return;
    }
    let f = fixture();
    let addr = free_addr();
    let port = addr.rsplit(':').next().unwrap().to_string();
    let browser = FakeBrowser {
        page: Page {
            title: "App".into(),
            ..page(200)
        },
        ..FakeBrowser::default()
    };
    let server = format!("sleep 0.2; exec python3 -m http.server {port} --bind 127.0.0.1");
    let url = format!("http://{addr}/");

    let c = run(
        &options(&f, &url, &browser, &["sh", "-c", &server]),
        &Cancel::default(),
    );

    assert_eq!(c.status, Status::Pass, "{c:?}");
    assert_eq!(c.name, "ui");
    assert_eq!(c.command, format!("sh -c \"{server}\""));
    assert_eq!(browser.calls.lock().unwrap().len(), 1);
    assert!(
        c.output.contains(&format!("GET {url} answered 200")),
        "{}",
        c.output
    );
    assert!(
        c.output
            .contains(&format!("screenshot: {}", f.screenshot.display())),
        "{}",
        c.output
    );
    assert!(
        TcpStream::connect(&addr).is_err(),
        "the dev server is still running"
    );
}

#[test]
fn reuses_a_server_that_already_answers() {
    let f = fixture();
    let url = serve();
    let browser = FakeBrowser {
        page: page(200),
        ..FakeBrowser::default()
    };

    let c = run(&options(&f, &url, &browser, &["false"]), &Cancel::default());

    assert_eq!(c.status, Status::Pass, "{c:?}");
    assert_eq!(
        c.reason,
        format!("a server already answers at {url}, so the dev server did not start")
    );
}

#[test]
fn fails_when_the_dev_server_never_answers() {
    let f = fixture();
    let url = format!("http://{}/", free_addr());
    let browser = FakeBrowser::default();
    let mut o = options(&f, &url, &browser, &["sh", "-c", "echo booting; sleep 30"]);
    o.timeout = Duration::from_millis(700);

    let c = run(&o, &Cancel::default());

    assert_eq!(c.status, Status::Fail);
    assert!(browser.calls.lock().unwrap().is_empty());
    assert!(c.output.contains("booting"), "{}", c.output);
    assert!(
        c.output
            .contains(&format!("{url} did not answer within 700ms")),
        "{}",
        c.output
    );
}

#[test]
fn fails_when_the_dev_server_exits() {
    let f = fixture();
    let url = format!("http://{}/", free_addr());
    let browser = FakeBrowser::default();

    let c = run(
        &options(
            &f,
            &url,
            &browser,
            &["sh", "-c", "echo missing script; exit 3"],
        ),
        &Cancel::default(),
    );

    assert_eq!(c.status, Status::Fail);
    assert!(c.output.contains("missing script"), "{}", c.output);
    assert!(c.output.contains("exited"), "{}", c.output);
}

#[test]
fn fails_without_a_server_or_a_dev_server() {
    let f = fixture();
    let url = format!("http://{}/", free_addr());
    let browser = FakeBrowser::default();

    let c = run(&options(&f, &url, &browser, &[]), &Cancel::default());

    assert_eq!(c.status, Status::Fail);
    assert!(
        c.output.contains("no dev server is configured"),
        "{}",
        c.output
    );
}

#[test]
fn page_errors_and_a_bad_status_fail_the_check() {
    let url = serve();
    for bad in [
        page(500),
        page(0),
        Page {
            errors: vec!["TypeError: x is undefined".into()],
            ..page(200)
        },
        Page {
            error: "net::ERR_CONNECTION_REFUSED".into(),
            ..Page::default()
        },
    ] {
        let f = fixture();
        let browser = FakeBrowser {
            page: bad.clone(),
            ..FakeBrowser::default()
        };

        let c = run(&options(&f, &url, &browser, &[]), &Cancel::default());

        assert_eq!(c.status, Status::Fail, "{bad:?}");
    }
}

#[test]
fn console_errors_are_listed_but_do_not_fail() {
    let f = fixture();
    let url = serve();
    let browser = FakeBrowser {
        page: Page {
            console: vec!["Failed to load favicon".into()],
            ..page(200)
        },
        ..FakeBrowser::default()
    };

    let c = run(&options(&f, &url, &browser, &[]), &Cancel::default());

    assert_eq!(c.status, Status::Pass);
    assert!(
        c.output.contains("console.error: Failed to load favicon"),
        "{}",
        c.output
    );
}

#[test]
fn many_browser_errors_are_shortened_in_the_report_and_complete_in_the_log() {
    let f = fixture();
    let url = serve();
    let browser = FakeBrowser {
        page: Page {
            errors: (0..100).map(|n| format!("error {n}")).collect(),
            omitted: 7,
            ..page(200)
        },
        ..FakeBrowser::default()
    };

    let c = run(&options(&f, &url, &browser, &[]), &Cancel::default());

    assert_eq!(c.status, Status::Fail);
    assert!(c.output_cut);
    assert!(!c.output.contains("uncaught: error 0\n"));
    assert!(c.output.contains("7 more browser errors are left out"));
    assert!(c.log.contains("uncaught: error 0\n") && c.log.contains("uncaught: error 99\n"));
}

#[test]
fn a_missing_browser_skips_the_check() {
    let f = fixture();
    let url = serve();
    let browser = FakeBrowser {
        fail: Some(CaptureError::Unavailable("node is not installed".into())),
        ..FakeBrowser::default()
    };

    let c = run(&options(&f, &url, &browser, &[]), &Cancel::default());

    assert_eq!(c.status, Status::Skipped);
    assert_eq!(c.reason, "node is not installed");
}

#[test]
fn a_browser_error_fails_the_check() {
    let f = fixture();
    let url = serve();
    let browser = FakeBrowser {
        fail: Some(CaptureError::Failed("capture crashed".into())),
        ..FakeBrowser::default()
    };

    let c = run(&options(&f, &url, &browser, &[]), &Cancel::default());

    assert_eq!(c.status, Status::Fail);
    assert!(c.output.contains("capture crashed"), "{}", c.output);
}

#[test]
fn the_screenshot_path_is_per_repo_and_run() {
    let at = chrono::Utc
        .with_ymd_and_hms(2026, 10, 26, 20, 30, 5)
        .unwrap();

    let a = screenshot_path("/cache".as_ref(), "/work/acme/app", at);
    let b = screenshot_path("/cache".as_ref(), "/work/other/app", at);

    let a = a.display().to_string();
    assert!(a.starts_with("/cache/folio-verify/screenshots/app-"), "{a}");
    assert!(a.ends_with("/20261026-203005.png"), "{a}");
    assert_ne!(a, b.display().to_string());
}

#[test]
fn playwright_captures_a_real_page() {
    if std::env::var("FOLIO_VERIFY_LIVE_UI").as_deref() != Ok("1") {
        eprintln!("set FOLIO_VERIFY_LIVE_UI=1 to install playwright-core and open Chrome");
        return;
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        let body = r#"<title>Fixture</title><h1>Hello</h1><script>for (let i = 0; i < 150; i++) console.error("noisy".repeat(1000)); setTimeout(() => { throw new Error("boom") })</script>"#;
        for mut conn in listener.incoming().flatten() {
            let mut buf = [0u8; 2048];
            let _ = conn.read(&mut buf);
            let _ = write!(
                conn,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let tools = tempfile::tempdir().unwrap();
    let repo = tempfile::tempdir().unwrap();
    let shot = tools.path().join("shot.png");

    let page = folio_verify::ui::Playwright {
        tool_dir: tools.path().join("tool"),
    }
    .capture(
        &CaptureRequest {
            repo: repo.path().to_path_buf(),
            url: format!("http://{addr}/"),
            screenshot: shot.clone(),
            timeout: Duration::from_secs(30),
        },
        &Cancel::default(),
    )
    .unwrap();

    assert_eq!(page.status, 200);
    assert_eq!(page.title, "Fixture");
    assert_eq!(page.errors.len(), 1);
    assert_eq!(page.console.len(), 100);
    assert_eq!(page.console[0].len(), 2000);
    assert_eq!(page.omitted, 50);
    assert!(fs::metadata(&shot).is_ok_and(|m| m.len() > 0));
}
