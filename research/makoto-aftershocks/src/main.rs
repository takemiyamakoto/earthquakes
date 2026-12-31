mod model;
mod study;
mod table;

fn tier(args: &[String]) -> study::Tier {
    match args.get(1).map(String::as_str) {
        Some("first") => study::Tier::First,
        Some("mechanism") => study::Tier::Mechanism,
        _ => panic!("first or mechanism"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    match args.first().map(String::as_str) {
        Some("table") => study::table(&root),
        Some("dev") => study::develop(&root, tier(&args)),
        Some("final") => study::finish(&root, tier(&args)),
        Some("export") => study::export(&root, tier(&args)),
        Some("check") => study::check(&root, tier(&args)),
        Some("memory") => study::memory(&root),
        Some("quiet") => study::quiet(&root),
        Some("groups") => study::groups(&root, tier(&args)),
        _ => eprintln!(
            "aftershocks table | dev | final | groups | export | check, then first | mechanism"
        ),
    }
}
