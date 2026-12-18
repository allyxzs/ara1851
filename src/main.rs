use ara1851::grafico::chart_svg;
use ara1851::nucleo::{demo_result, plan, Result};

fn show(res: &Result) {
    println!("ARA 1851 — Scooter and Micromobility Planner (demo, 2026-12-18)");
    for r in &res.rows {
        println!("- {:<24} {:>10}  {}", r.label, r.value, r.detail);
    }
    println!("total_km={} · total_minutes={} · total_cost={} · battery_needed_percent={} · battery_remaining_percent={} · co2_saved_kg={} · safety_score={}",
        res.total_km, res.total_minutes, res.total_cost, res.battery_needed, res.battery_remaining, res.co2_saved_kg, res.safety_score);
    for note in &res.notes {
        println!("* {note}");
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|x| x == "--lang") {
        args.drain(i..usize::min(i + 2, args.len()));
    }
    match args.first().map(|s| s.as_str()) {
        Some("--version") => println!("ara1851 1.0.0"),
        Some("demo") => show(&demo_result()),
        Some("plan") => {
            let path = match args.get(1) { Some(p) => p, None => { eprintln!("usage: ara1851 plan <file.json>"); std::process::exit(2); } };
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1); });
            match ara1851::json::parse(&text).and_then(|v| plan(&v)) {
                Ok(res) => show(&res),
                Err(e) => { eprintln!("{e}"); std::process::exit(1); }
            }
        }
        Some("grafico") => {
            let svg = chart_svg(&demo_result());
            match args.get(1) {
                Some(path) => std::fs::write(path, svg).expect("write chart"),
                None => print!("{svg}"),
            }
        }
        Some("serve") => { if let Err(e) = ara1851::web::serve() { eprintln!("{e}"); std::process::exit(1); } }
        _ => println!("usage: ara1851 demo | plan <file.json> | grafico [path] | serve | --version [--lang en|pt|es]"),
    }
}
