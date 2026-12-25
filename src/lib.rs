// An association's index may hold any value. It is ordered by text taken when
// it is made, so later changes through a shared block cannot disturb the map.
#![allow(clippy::mutable_key_type)]

pub const RCALC_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod argcheck;
pub mod assoc;
pub mod block;
pub mod blum;
pub mod builtins;
pub mod calc;
pub mod cli;
pub mod clock;
pub mod config;
pub mod custom;
pub mod errors;
pub mod eval;
pub mod fixed;
pub mod help;
pub mod input;
pub mod lexer;
pub mod manual;
pub mod matrix;
pub mod mcp;
pub mod number;
pub mod octets;
pub mod parser;
pub mod place;
pub mod rand;
pub mod ratio;
pub mod reference;
pub mod scan;
pub mod sha1;
pub mod show;
pub mod special;
pub mod value;

/// Run `f` on a thread whose stack is large enough for the evaluator's deepest
/// allowed recursion, even in debug builds.
pub fn with_deep_stack<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    // Unoptimized frames are several times larger. Pages are only committed if used.
    let stack = if cfg!(debug_assertions) {
        256 << 20
    } else {
        64 << 20
    };
    std::thread::scope(|scope| {
        let worker = std::thread::Builder::new()
            .stack_size(stack)
            .spawn_scoped(scope, f)
            .expect("spawn evaluator thread");
        worker
            .join()
            .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
    })
}
