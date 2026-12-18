use ara1783::grafico::grafico_svg;
use ara1783::nucleo::{demo, parse_and_compute};
use ara1783::web::serve;
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        if i + 1 < args.len() { lang = args[i + 1].clone(); }
        args.drain(i..(i + 2).min(args.len()));
    }
    let cmd = args.first().cloned().unwrap_or_else(|| "demo".into());
    let fail = |e: String| -> ! { eprintln!("error: {}", e); std::process::exit(2) };
    match cmd.as_str() {
        "--version" | "version" => println!("ara1783 1.0.0"),
        "demo" => print!("{}", demo().format(&lang)),
        "atlas" => {
            if args.len() < 2 { eprintln!("usage: ara1783 atlas <file.json>"); std::process::exit(2); }
            let body = std::fs::read_to_string(&args[1]).unwrap_or_else(|e| fail(e.to_string()));
            match parse_and_compute(&body) { Ok(r) => print!("{}", r.format(&lang)), Err(e) => fail(e) }
        }
        "grafico" => {
            if args.len() > 1 {
                std::fs::write(&args[1], grafico_svg()).unwrap_or_else(|e| fail(e.to_string()));
            } else { print!("{}", grafico_svg()); }
        }
        "serve" => { if let Err(e) = serve() { fail(e.to_string()); } }
        other => { eprintln!("unknown command: {} (demo|atlas|grafico|serve|--version)", other); std::process::exit(2); }
    }
}
