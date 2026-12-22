# Backlog

Last updated: 2026-12-22. Goal: pass the upstream `calc` tests in `tests/upstream/`.

## Where things stand

- Upstream: **1,163 of 3,753** pass in release, 2,588 fail, 2 are skipped.
- Debug baseline (`tests/upstream/passing.txt`): 1,161 cases (slow passes are left out).
- `cargo test`, clippy and fmt were clean on 2026-12-22.
- **Nothing is committed.** The working tree holds the upstream suite, its runner,
  and the parser work (braced functions, `!`, `&&`, `||`, `++`, `+=`).

## Start here

1. Run `cargo clean`. `target/debug` points at an old copy under `target/package/`,
   so `cargo build` reports success without rebuilding.
2. Review and commit the current work (on a branch, not `main`).
3. Refresh the failure list:
   `cargo test --release --test upstream_regress` writes
   `target/upstream_failures.tsv`.

## Next, in order

| # | Task | Where | Cases now failing | Done when |
|---|------|-------|-------------------|-----------|
| 1 | `-7^2` must be `-49` (gives `49`) | `parser.rs` `parse_unary`/`parse_power` | wrong result, not counted separately | `-7^2` is `-49`, `-16^-2` is `-1/256` |
| 2 | `appr` third argument (rounding mode) | `builtins.rs` | 106 | `appr(5.44,-0.1,0)` matches `calc` |
| 3 | Bit operators `&`, `\|`, then `<<`, `>>` | `lexer.rs`, `parser.rs`, `eval.rs` | 37 stop at `&` | `7&18==2`, `3\|17==19`, `3<<4==48` |
| 4 | Optional arguments of other builtins (`randbit(n)`, `quomod` with 5) | `builtins.rs` | 28 + 16, more likely | signatures match `calc help <name>` |
| 5 | `undefine`, chained `++++x` (increments only once) | `parser.rs`, `eval.rs` | not counted | `regress.cal` 167 and 2229–2245 pass |
| 6 | `.` (last value) and member access | `lexer.rs`, `parser.rs` | 26 stop at `.` | check which of the two upstream uses first |
| 7 | `mat`, `obj`, `read` | new language features | likely much of "cannot index", "size() requires a list" | design before coding |

Counts are the first error hit per case; fixing one can expose another in the same
case. The largest groups are still undiagnosed: "result is not 1" (522), "not a
number" (314), "undefined variable" (285) and parse errors (173 + 63 + 35).

## Open decisions

- **License:** `LICENSE` says MIT, `Cargo.toml` says LGPL-2.1. Settle this before
  publishing with the LGPL test files included.
- **"Full parity" wording** in `README.md` and `CLAUDE.md` holds for builtin names,
  not behaviour. Reword or keep.

## Behaviour changes not yet reviewed

- Functions no longer see their caller's local variables.
- `isdefined` reports functions (1 builtin, 2 user), no longer variables.
- Recursion errors after 512 calls; all binaries run on a larger stack.
