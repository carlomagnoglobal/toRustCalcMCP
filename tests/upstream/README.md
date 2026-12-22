# Upstream `calc` test suite

`cal/` holds `regress.cal` and every `test*.cal` from
[lcn2/calc](https://github.com/lcn2/calc), commit
`c8edd3eeffc7ba65ed7726ac0872c3ce6d608591` (2026-10-03), **unmodified**.
Copyright David I. Bell, Landon Curt Noll, Ernest Bowen and others; licensed
under LGPL-2.1 (see `COPYING-LGPL`). Do not edit these files.

## How they run

`rcalc` does not implement enough of the calc language to execute `regress.cal`
directly, so `tests/upstream_regress.rs` evaluates each `vrfy(expr, label)`
assertion on its own:

- A case passes only if `expr` evaluates to `1`.
- Earlier statements of the same function are replayed as best-effort setup.
  Statements the port cannot parse are ignored, so loops and branches are not
  reproduced faithfully. A pass or fail can therefore differ from a real run.
- Cases that would run a shell or read stdin are skipped.
- The `test*.cal` files are used by `regress.cal` through `read`, which the
  port does not implement. Only the `vrfy` lines written in them are run.

`passing.txt` is the baseline (slow passes, over 1 s, are left out so that load
cannot make it flaky). `cargo test` fails if a listed case stops
passing; it does **not** require the other cases to pass.

```sh
cargo test --release --test upstream_regress -- --nocapture   # summary
UPDATE_UPSTREAM_BASELINE=1 cargo test --release --test upstream_regress
cargo test --release --test upstream_regress -- --ignored     # full parity (fails today)
```

The last run writes every non-passing case, with its reason, to
`target/upstream_failures.tsv`.
