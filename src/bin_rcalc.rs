use torustcalcmcp::cli;

fn main() {
    let status = torustcalcmcp::with_deep_stack(run).unwrap_or_else(|message| {
        eprintln!("error: {message}");
        2
    });
    std::process::exit(status);
}

fn run() -> Result<i32, String> {
    let args: Vec<String> = std::env::args().collect();
    let (cfg, exprs) = cli::parse_args(&args[1..])?;
    cli::run(cfg, exprs)
}
