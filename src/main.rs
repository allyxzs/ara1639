use ara1639::{compute, demo_input, grafico_svg, input_json, parse_input, result_json, PAGINA, PORTA};
use std::io::{Read, Write};
use std::net::TcpListener;
fn demo_json() -> String {
    let i = demo_input();
    format!("{{\"input\":{},\"result\":{}}}", input_json(i), result_json(compute(i).unwrap()))
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ARA 1639 on http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        if let Ok(mut st) = stream {
            let mut buf = [0u8; 16384];
            let got = st.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..got]).to_string();
            let (code, ct, body) = if req.starts_with("GET / ") || req.starts_with("GET / HTTP") {
                (200, "text/html; charset=utf-8", PAGINA.to_string())
            } else if req.starts_with("GET /api/health") {
                (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1639\",\"porta\":{}}}", PORTA))
            } else if req.starts_with("GET /api/demo") {
                (200, "application/json", demo_json())
            } else if req.starts_with("POST /api/analyze") {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
                let input = parse_input(body);
                match compute(input) {
                    Ok(r) => (200, "application/json", format!("{{\"input\":{},\"result\":{}}}", input_json(input), result_json(r))),
                    Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
                }
            } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
            let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ct, body.len(), body);
            let _ = st.write_all(resp.as_bytes());
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => println!("{}", demo_json()),
        Some("--version") | Some("version") => println!("ara1639 1.0.0"),
        Some("analyze") => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: analyze <file.json>"); std::process::exit(2) });
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1) });
            let input = parse_input(&text);
            match compute(input) {
                Ok(r) => println!("{{\"input\":{},\"result\":{}}}", input_json(input), result_json(r)),
                Err(e) => { println!("{{\"error\":\"{}\"}}", e); std::process::exit(1); }
            }
        }
        Some("grafico") => {
            if let Some(p) = args.get(1) { std::fs::write(p, grafico_svg()).unwrap(); }
            else { print!("{}", grafico_svg()); }
        }
        Some("serve") => serve(),
        _ => { eprintln!("usage: demo | analyze <file.json> | grafico [path] | serve | --version"); std::process::exit(2); }
    }
}
