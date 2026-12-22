use torustcalcmcp::cli;

fn main() -> Result<(), String> {
    torustcalcmcp::with_deep_stack(run)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let (cfg, exprs) = cli::parse_args(&args[1..])?;
    cli::run(cfg, exprs)
}
