use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

const INDEX_HTML: &[u8] = include_bytes!("../../../web/index.html");
const STYLES_CSS: &[u8] = include_bytes!("../../../web/styles.css");
const APP_JS: &[u8] = include_bytes!("../../../web/app.js");
const VIEWPORT_JS: &[u8] = include_bytes!("../../../web/viewport.js");
const I18N_JS: &[u8] = include_bytes!("../../../web/i18n.js");
const WASM_JS: &[u8] = include_bytes!("../../../web/pkg/kerf_wasm.js");
const WASM_BG: &[u8] = include_bytes!("../../../web/pkg/kerf_wasm_bg.wasm");

pub fn serve_studio(host: &str, port: u16, open_browser: bool) -> Result<(), String> {
    let addr = format!("{host}:{port}");
    let listener =
        TcpListener::bind(&addr).map_err(|e| format!("failed to bind {addr}: {e}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|e| format!("failed to query local_addr: {e}"))?;
    let url = format!("http://{}:{}", local_addr.ip(), local_addr.port());

    println!("Kerf3D Studio serving at {url}");
    let _ = std::io::stdout().flush();

    if open_browser {
        open_url_opt_in(&url);
    }

    for stream in listener.incoming() {
        match stream {
            Ok(conn) => {
                std::thread::spawn(move || {
                    let _ = handle_connection(conn);
                });
            }
            Err(e) => {
                eprintln!("studio accept error: {e}");
            }
        }
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }

    // Drain remaining HTTP headers
    let mut hdr = String::new();
    loop {
        hdr.clear();
        let n = reader.read_line(&mut hdr)?;
        if n == 0 || hdr == "\r\n" || hdr == "\n" {
            break;
        }
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or("/");

    if method != "GET" && method != "HEAD" {
        return write_response(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain; charset=utf-8",
            b"Method Not Allowed",
            false,
        );
    }

    let head_only = method == "HEAD";
    match lookup_asset(path) {
        Some((mime, body)) => write_response(&mut stream, "200 OK", mime, body, head_only),
        None => write_response(
            &mut stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            b"Not Found",
            head_only,
        ),
    }
}

fn lookup_asset(path: &str) -> Option<(&'static str, &'static [u8])> {
    match path {
        "/" | "/index.html" => Some(("text/html; charset=utf-8", INDEX_HTML)),
        "/styles.css" => Some(("text/css; charset=utf-8", STYLES_CSS)),
        "/app.js" => Some(("application/javascript; charset=utf-8", APP_JS)),
        "/viewport.js" => Some(("application/javascript; charset=utf-8", VIEWPORT_JS)),
        "/i18n.js" => Some(("application/javascript; charset=utf-8", I18N_JS)),
        "/pkg/kerf_wasm.js" => Some(("application/javascript; charset=utf-8", WASM_JS)),
        "/pkg/kerf_wasm_bg.wasm" => Some(("application/wasm", WASM_BG)),
        _ => None,
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn open_url_opt_in(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", url])
        .spawn();
}
