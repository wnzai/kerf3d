use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Command, Stdio};

fn kerf3d_bin() -> &'static str {
    env!("CARGO_BIN_EXE_kerf3d")
}

#[test]
fn cli_presets_build_inspect_bench_roundtrip() {
    // 1. presets --json
    let out = Command::new(kerf3d_bin())
        .args(["presets", "--json"])
        .output()
        .expect("run presets");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let presets: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(presets.as_array().unwrap().len(), 6);

    // 2. build to temp dir across .3mf, .stl, .step, .obj
    let tmp = std::env::temp_dir().join(format!("kerf3d_cli_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    for ext in ["3mf", "stl", "step", "obj"] {
        let dest = tmp.join(format!("hook.{ext}"));
        let out = Command::new(kerf3d_bin())
            .args([
                "build",
                "desk-hook",
                "--param",
                "wall_mm=7.5",
                "--out",
                dest.to_str().unwrap(),
            ])
            .output()
            .expect("run build");
        assert!(
            out.status.success(),
            "build {ext} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(std::fs::metadata(&dest).unwrap().len() > 100);
    }

    // 3. inspect preset + inspect exported 3MF & STL files
    let out = Command::new(kerf3d_bin())
        .args([
            "inspect",
            "shelf-bracket",
            "--material",
            "petg",
            "--load-kg",
            "8.0",
            "--overhang-deg",
            "45",
            "--json",
        ])
        .output()
        .expect("run inspect preset");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["combined"]["is_watertight"], true);
    assert_eq!(report["combined"]["boundary_edges"], 0);
    assert_eq!(report["combined"]["material"]["material_id"], "petg");

    for file in ["hook.3mf", "hook.stl"] {
        let path = tmp.join(file);
        let out = Command::new(kerf3d_bin())
            .args(["inspect", path.to_str().unwrap(), "--json"])
            .output()
            .expect("run inspect file");
        assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
        let r: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(r["combined"]["is_watertight"], true);
    }

    // 4. bench --iterations 1 --json
    let out = Command::new(kerf3d_bin())
        .args(["bench", "--iterations", "1", "--json"])
        .output()
        .expect("run bench");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let rows: Value = serde_json::from_slice(&out.stdout).unwrap();
    let arr = rows.as_array().unwrap();
    assert_eq!(arr.len(), 6);
    for row in arr {
        assert_eq!(row["watertight"], true, "bench row not watertight: {row}");
        assert!(row["stl_bytes"].as_u64().unwrap() > 100);
        assert!(row["threemf_bytes"].as_u64().unwrap() > 100);
        assert!(row["step_bytes"].as_u64().unwrap() > 100);
    }

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn cli_mcp_stdio_jsonrpc_roundtrip() {
    let tmp = std::env::temp_dir().join(format!("kerf3d_mcp_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let export_path = tmp.join("mcp_gear.3mf");

    let mut child = Command::new(kerf3d_bin())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn kerf3d mcp");

    {
        let stdin = child.stdin.as_mut().unwrap();
        let reqs = vec![
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}"#.to_string(),
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_string(),
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#.to_string(),
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_presets","arguments":{}}}"#.to_string(),
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"build_model","arguments":{"preset":"hinge-box","params":{"length_mm":84}}}}"#.to_string(),
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"inspect_model","arguments":{"preset":"desk-hook","material":"petg","load_kg":6.0}}}"#.to_string(),
            format!(
                r#"{{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{{"name":"export_model","arguments":{{"preset":"planetary-gear","format":"3mf","out_path":"{}"}}}}}}"#,
                export_path.to_str().unwrap().replace('\\', "\\\\")
            ),
        ];
        for r in reqs {
            writeln!(stdin, "{r}").unwrap();
        }
    }

    let output = child.wait_with_output().expect("wait mcp");
    assert!(
        output.status.success(),
        "mcp stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.trim().is_empty()).collect();
    // 6 requests with IDs (notification produces no response)
    assert_eq!(lines.len(), 6, "expected 6 JSON-RPC responses, got:\n{stdout}");

    let r1: Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(r1["id"], 1);
    assert_eq!(r1["result"]["serverInfo"]["name"], "kerf3d");

    let r2: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(r2["id"], 2);
    let tools = r2["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 4);

    let r3: Value = serde_json::from_str(lines[2]).unwrap();
    assert_eq!(r3["result"]["isError"], false);
    assert!(r3["result"]["content"][0]["text"].as_str().unwrap().contains("desk-hook"));

    let r4: Value = serde_json::from_str(lines[3]).unwrap();
    assert_eq!(r4["result"]["isError"], false);
    let build_txt: Value =
        serde_json::from_str(r4["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(build_txt["name"], "hinge-box");
    assert_eq!(build_txt["parts"].as_array().unwrap().len(), 3);

    let r5: Value = serde_json::from_str(lines[4]).unwrap();
    assert_eq!(r5["result"]["isError"], false);
    let inspect_txt: Value =
        serde_json::from_str(r5["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(inspect_txt["combined"]["is_watertight"], true);

    let r6: Value = serde_json::from_str(lines[5]).unwrap();
    assert_eq!(r6["result"]["isError"], false);
    assert!(export_path.exists());
    assert!(std::fs::metadata(&export_path).unwrap().len() > 200);

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn cli_studio_serves_embedded_html_and_wasm() {
    let mut child = Command::new(kerf3d_bin())
        .args(["studio", "--host", "127.0.0.1", "--port", "0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn kerf3d studio");

    let stdout = child.stdout.take().expect("studio stdout");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    reader.read_line(&mut line).expect("read bound URL");
    let url = line
        .trim()
        .strip_prefix("Kerf3D Studio serving at ")
        .expect("expected serving URL prefix");
    let addr = url.strip_prefix("http://").expect("expected http:// URL");

    let http_get = |path: &str| -> (String, Vec<u8>) {
        let mut conn = TcpStream::connect(addr).expect("connect to studio");
        write!(
            conn,
            "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut buf = Vec::new();
        conn.read_to_end(&mut buf).unwrap();
        let sep = buf
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("HTTP header separator");
        let headers = String::from_utf8_lossy(&buf[..sep]).to_string();
        let body = buf[sep + 4..].to_vec();
        (headers, body)
    };

    // 1. index.html
    let (h_html, b_html) = http_get("/");
    assert!(h_html.contains("200 OK"), "unexpected html status: {h_html}");
    assert!(h_html.contains("text/html"), "unexpected html mime: {h_html}");
    let html_str = String::from_utf8_lossy(&b_html);
    assert!(html_str.contains("KERF3D") && html_str.contains("gl-canvas"));

    // 2. pkg/kerf_wasm_bg.wasm with exact application/wasm MIME + WASM magic bytes
    let (h_wasm, b_wasm) = http_get("/pkg/kerf_wasm_bg.wasm");
    assert!(h_wasm.contains("200 OK"), "unexpected wasm status: {h_wasm}");
    assert!(
        h_wasm.contains("Content-Type: application/wasm"),
        "expected application/wasm header, got: {h_wasm}"
    );
    assert_eq!(&b_wasm[0..4], b"\0asm", "missing WASM magic header");
    assert!(b_wasm.len() > 100_000, "wasm binary unexpectedly small");

    // 3. pkg/kerf_wasm.js
    let (h_js, b_js) = http_get("/pkg/kerf_wasm.js");
    assert!(h_js.contains("200 OK"));
    assert!(h_js.contains("application/javascript"));
    assert!(!b_js.is_empty());

    // 4. Cleanly terminate background studio server
    let _ = child.kill();
    let _ = child.wait();
}
