use std::env;
use torustcalcmcp::cli;
use torustcalcmcp::mcp;

fn main() {
    let status = torustcalcmcp::with_deep_stack(run).unwrap_or_else(|message| {
        eprintln!("error: {message}");
        2
    });
    std::process::exit(status);
}

fn run() -> Result<i32, String> {
    let args: Vec<String> = env::args().collect();
    let args = &args[1..];

    // Check for --mcp flag
    if args.contains(&"--mcp".to_string()) || args.contains(&"mcp".to_string()) {
        mcp::serve_stdio().map_err(|e| e.to_string())?;
        return Ok(0);
    }

    let (cfg, exprs) = cli::parse_args(args)?;
    cli::run(cfg, exprs)
}
