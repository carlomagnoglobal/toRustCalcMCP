# Backlog

Last updated: 2026-12-22. Goal: pass the upstream `calc` tests in `tests/upstream/`.

## Where things stand

- Upstream: **1,749 of 3,753** pass in release, 2,002 fail, 2 are skipped.
- Debug baseline (`tests/upstream/passing.txt`): 1,745 cases (slow passes are left out).
- `cargo test`, clippy and fmt were clean on 2026-12-23.
- Latest release: `v0.8.0`.

## Start here

1. Refresh the failure list:
   `cargo test --release --test upstream_regress` writes
   `target/upstream_failures.tsv`.
2. Start task 1 below. `calc -p` is installed and is the reference for expected values.

## Next, in order

| # | Task | Where | Cases | Done when |
|---|------|-------|-------|-----------|
| 1 | `sha1` hash states and `hash` of calc values (changes what `sha1` returns) | `builtins.rs`, `value.rs` | about 10 | match `calc help <name>` |
| 2 | Complex arguments to transcendentals; `pi` beyond 100 digits | `number.rs` | part of "not a number" | match `calc` |
| 3 | File mode `w+` and friends; `eps` in `calc_functions` signatures | `builtins.rs` | some file cases | match `calc help fopen` |
| 4 | `mat`, `obj`, `read` | new language features | likely "cannot index" (82), "size() requires a list" (48) | design before coding |

"Result is not 1" is still the largest group (566). The mismatches that can be
reproduced from a single expression are mostly the random generators; the rest
depend on earlier setup, so triage them by function body, starting with
`test_functions` and `test_newop`.

Other large groups: "undefined variable" (283), "undefined function" (89), "not a
number" (86), parse errors (about 140).

Slow: 11 statements hit the 5 s limit in debug builds, nine of them
`ln(exp(x)^n)` checks (`regress.cal` around line 2985). Cause not yet confirmed;
the suite now takes about 110 s in debug, up from 60 s.

## Needs your decision

- **`base()` / `base2()`:** in `calc` these are display modes (`base(16)` prints
  `0xff`); the port uses `base()` to set input and output radix. Matching `calc`
  breaks that documented behaviour.
- **Seeded random numbers:** matching `randombit` values means porting `calc`'s
  generator. About 23 cases.

## Open decisions

- **"Full parity" wording** in `README.md` and `CLAUDE.md` holds for builtin names,
  not behaviour. Reword or keep.

## Behaviour changes not yet reviewed

- Functions no longer see their caller's local variables.
- `isdefined` reports functions (1 builtin, 2 user), no longer variables.
- Recursion errors after 512 calls; all binaries run on a larger stack.
- `appr` defaults to ties-to-even like `calc` (`appr(2.5,1)` was `3`, now `2`).
- `scale(x,n)` is `x * 2^n` and needs both arguments; it used to round to `n` decimals.
- `fopen` returns a file value shown as `file(3)`, no longer the number `3`.
- `euler` and `sizeof` return different (now `calc`-matching) values.
- Not yet released: functions accept a trailing `eps`; `.` is the last result.
- `acovercos`, `ahacoversin`, `ahavercos` and `ahacovercos` follow `calc help`,
  but `calc` itself returns different values.
- 0.8.0: `+=` and friends group to the left, `--(expr)` is a
  decrement, and `cfsim`'s second argument is a rounding mode, and `fprintf`
  formats its second argument.
- 0.7.0: `010` is octal (8), strings process `\\` escapes, `dm2d` and
  friends wrap to one turn, `str(1/3)` gives 20 digits, `printf` honours width.
