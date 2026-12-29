//! Reference measurements from a throwaway Chromium process. No script injection.
//! Only the hardcoded local fixtures in this repository enter the test browser.
use serde_json::{Value, json};
use std::{
    fs, io,
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};
pub type TestResult<T> = Result<T, Box<dyn std::error::Error>>;
struct ChildGuard {
    process: Child,
    dir: PathBuf,
}
impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}
pub struct Chrome {
    _proc: ChildGuard,
    ws: WebSocket<TcpStream>,
    session: String,
    frame: String,
    seq: u64,
    pub version: String,
}
impl Chrome {
    pub fn open() -> TestResult<Self> {
        let exe = std::env::var_os("LAYOUT_CHROMIUM")
            .ok_or("Set LAYOUT_CHROMIUM to a Chromium or Chrome executable")?;
        let dir = std::env::temp_dir().join(format!("layout-fixtures-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let mut cmd = Command::new(exe);
        cmd.args([
            "--headless",
            "--remote-debugging-port=0",
            "--disable-gpu",
            "--disable-background-networking",
            "--disable-extensions",
            "--no-first-run",
            "--hide-scrollbars",
            "--disable-dev-shm-usage",
            "--host-resolver-rules=MAP * ~NOTFOUND",
        ]);
        if std::env::var_os("LAYOUT_ISOLATED_CI").is_some() {
            cmd.arg("--no-sandbox");
        }
        let process = cmd
            .arg(format!("--user-data-dir={}", dir.display()))
            .arg("about:blank")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut proc = ChildGuard { process, dir };
        let start = Instant::now();
        let (port, path) = loop {
            if let Ok(v) = fs::read_to_string(proc.dir.join("DevToolsActivePort")) {
                let mut lines = v.lines();
                if let (Some(port), Some(path)) = (lines.next(), lines.next()) {
                    break (port.parse::<u16>()?, path.to_owned());
                }
            }
            if proc.process.try_wait()?.is_some() || start.elapsed() > Duration::from_secs(15) {
                return Err(io::Error::other("Chromium did not start").into());
            }
            thread::sleep(Duration::from_millis(30));
        };
        let tcp = TcpStream::connect(std::net::SocketAddr::from(([127, 0, 0, 1], port)))?;
        tcp.set_read_timeout(Some(Duration::from_secs(20)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(20)))?;
        let (ws, _) = tungstenite::client(format!("ws://127.0.0.1:{port}{path}"), tcp)?;
        let mut c = Self {
            _proc: proc,
            ws,
            session: String::new(),
            frame: String::new(),
            seq: 0,
            version: String::new(),
        };
        c.version = c.call("Browser.getVersion", json!({}))?["product"]
            .as_str()
            .unwrap()
            .into();
        let target = c.call("Target.createTarget", json!({"url":"about:blank"}))?;
        c.session = c.call(
            "Target.attachToTarget",
            json!({"targetId":target["targetId"],"flatten":true}),
        )?["sessionId"]
            .as_str()
            .unwrap()
            .into();
        c.call("Page.enable", json!({}))?;
        if std::env::var_os("LAYOUT_REFERENCE_DEFAULT").is_none() {
            c.call(
                "Emulation.setScriptExecutionDisabled",
                json!({"value":true}),
            )?;
        }
        c.frame = c.call("Page.getFrameTree", json!({}))?["frameTree"]["frame"]["id"]
            .as_str()
            .unwrap()
            .into();
        Ok(c)
    }
    fn call(&mut self, method: &str, params: Value) -> TestResult<Value> {
        self.seq += 1;
        let mut msg = json!({"id":self.seq,"method":method,"params":params});
        if !self.session.is_empty() {
            msg["sessionId"] = json!(&self.session);
        }
        self.ws.send(Message::Text(msg.to_string().into()))?;
        loop {
            if let Message::Text(data) = self.ws.read()? {
                let mut reply: Value = serde_json::from_str(&data)?;
                if reply["id"].as_u64() == Some(self.seq) {
                    if let Some(error) = reply.get("error") {
                        return Err(format!("{method} failed {error}").into());
                    }
                    return Ok(reply["result"].take());
                }
            }
        }
    }
    pub fn measure(&mut self, html: &str, w: u32, h: u32, dark: bool) -> TestResult<Value> {
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":w,"height":h,"deviceScaleFactor":1,"mobile":false}),
        )?;
        let theme = if dark { "dark" } else { "light" };
        self.call(
            "Emulation.setEmulatedMedia",
            json!({"media":"screen","features":[{"name":"prefers-color-scheme","value":theme}]}),
        )?;
        self.call(
            "Page.setDocumentContent",
            json!({"frameId":self.frame,"html":html}),
        )?;
        self.call(
            "DOMSnapshot.captureSnapshot",
            json!({"computedStyles":[],"includeDOMRects":true}),
        )
    }
}
