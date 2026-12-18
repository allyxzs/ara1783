use ara1783::grafico::grafico_svg;
use ara1783::nucleo::{compute, demo, parse_and_compute};
use ara1783::web::{serve_listener, PAGE};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
#[test]
fn demo_ok() {
    let r = demo();
    assert_eq!(r.stats.len(), 4);
    assert!(!r.bars.is_empty() && !r.items.is_empty());
    for (_, pct, _) in &r.bars { assert!((0..=100).contains(pct)); }
}
#[test]
fn invalid_errs() {
    assert!(compute(2030, 2020, "all").is_err());
    assert!(compute(1960, 2026, "curling").is_err());
    assert!(parse_and_compute("{}").is_err());
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().starts_with("<svg"));
}
#[test]
fn trilingual_page_and_readmes() {
    for x in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(x), "missing {}", x);
    }
    // equal key counts per dictionary: count quoted keys in each lang block roughly via markers
    let en = PAGE.split("\"en\":").nth(1).unwrap().split("\"pt\":").next().unwrap();
    let pt = PAGE.split("\"pt\":").nth(1).unwrap().split("\"es\":").next().unwrap();
    let es = PAGE.split("\"es\":").nth(1).unwrap().split("};").next().unwrap();
    let keys = |b: &str| b.matches("\": \"").count();
    assert_eq!(keys(en), keys(pt)); assert_eq!(keys(en), keys(es));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"));
    }
}
#[test]
fn server_health_demo_post() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || serve_listener(listener));
    let req = |raw: &str| -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(raw.as_bytes()).unwrap();
        let mut out = String::new(); s.read_to_string(&mut out).unwrap(); out
    };
    assert!(req("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n").contains("\"agente\":\"ara1783\""));
    assert!(req("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n").contains("\"stats\""));
    let body = r#"{"from": 1960, "to": 2026, "sport": "all"}"#;
    let post = format!("POST /api/atlas HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}", body.len(), body);
    assert!(req(&post).contains("200"));
    let bad = r#"{"from": 2030, "to": 2020, "sport": "all"}"#;
    let post = format!("POST /api/atlas HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}", bad.len(), bad);
    assert!(req(&post).contains("400"));
    assert!(req("GET / HTTP/1.1\r\nHost: x\r\n\r\n").contains("ARA 1783"));
}
