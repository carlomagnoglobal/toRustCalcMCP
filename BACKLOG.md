# Backlog

Last updated: 2026-12-22. Goal: pass the upstream `calc` tests in `tests/upstream/`.

## Where things stand

- Upstream: **1,291 of 3,753** pass in release, 2,460 fail, 2 are skipped.
- Debug baseline (`tests/upstream/passing.txt`): 1,289 cases (slow passes are left out).
- `cargo test`, clippy and fmt were clean on 2026-12-22.
- `v0.5.0` is released (binaries for four platforms, Docker images).

## Start here

1. Refresh the failure list:
   `cargo test --release --test upstream_regress` writes
   `target/upstream_failures.tsv`.
2. Start task 1 below. `calc -p` is installed and is the reference for expected values.

## Next, in order

Triage of "result is not 1" (520 cases) found these causes. Counts are cases whose
assertion calls that builtin; a fix may not clear all of them.

| # | Task | Where | Cases | Done when |
|---|------|-------|-------|-----------|
| 1 | Comma operator, e.g. `for (s=0, i=0; ...)` (parse error today, so later checks see stale values) | `parser.rs` | part of the variable-only group | `regress.cal` 5502-5511 pass |
| 2 | Type predicates on files: port stores a file as a plain number, so `isint(f)` is 1 (`calc`: 0) | `value.rs`, `builtins.rs` | about 68 (`iseven`, `isint`, `isreal`, `isnum`, `issimple`) | a file is its own value type |
| 3 | `euler(n)` is wrong (`euler(2)` gives 3, `calc` gives -1) | `builtins.rs` | 6 | matches `calc` for n = 0..20 |
| 4 | `scale(x,n)` must be `x * 2^n`; port rounds to decimal places | `builtins.rs` | at least 1 | `scale(3,4)` is 48 |
| 5 | `sizeof` returns bytes; `calc` returns element storage (0 for `1`) | `builtins.rs` | 21 | match `calc help sizeof` |
| 6 | Output arguments: `quomod(x,y,a,b)` must set `a` and `b` | `eval.rs`, `builtins.rs` | 16 stop on arity | `regress.cal` 930-932 pass |
| 7 | `base()` is a display mode in `calc`; port sets input/output radix | `builtins.rs`, `config.rs` | 7, plus 8 for `base2` | match `calc help base` |
| 8 | Seeded generators differ, so `randombit` values never match | `number.rs` | 23 | port calc's generator, or record as out of scope |
| 9 | Assignment to an expression: `(v = 3) = 4`, `(v += 3) *= 4`, `++(b = a)`, `++++a` | `parser.rs`, `eval.rs` | several in `test_newop` | `regress.cal` 2202-2245 pass |

Not yet diagnosed: the rest of "result is not 1", "not a number" (318), "undefined
variable" (about 286) and parse errors (about 280). Also still missing: `undefine`,
`.`, `&= |= <<= >>=`, `mat`, `obj`, `read`, and optional arguments such as
`randbit(n)`.

## Open decisions

- **License:** `LICENSE` says MIT, `Cargo.toml` says LGPL-2.1. Settle this before
  publishing with the LGPL test files included.
- **"Full parity" wording** in `README.md` and `CLAUDE.md` holds for builtin names,
  not behaviour. Reword or keep.

## Behaviour changes not yet reviewed

- Functions no longer see their caller's local variables.
- `isdefined` reports functions (1 builtin, 2 user), no longer variables.
- Recursion errors after 512 calls; all binaries run on a larger stack.
- `appr` defaults to ties-to-even like `calc` (`appr(2.5,1)` was `3`, now `2`).
