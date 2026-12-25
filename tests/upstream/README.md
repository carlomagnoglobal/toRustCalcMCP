# Upstream `calc` test suite

`cal/` holds `regress.cal`, every `test*.cal` and `set8700.line` from
[lcn2/calc](https://github.com/lcn2/calc), commit
`c8edd3eeffc7ba65ed7726ac0872c3ce6d608591` (2026-10-03), **unmodified**.
Copyright David I. Bell, Landon Curt Noll, Ernest Bowen and others; licensed
under LGPL-2.1 (see `COPYING-LGPL`). Do not edit these files.

`lib/` holds, from the same commit and also unmodified, the library files that
`regress.cal` reads. They are LGPL-2.1 too, except `dotest.cal` and
`screen.cal` (The Unlicense) and `fnv_tool.cal` (its own permissive notice);
each file says which. `gvec.cal` is left out because it carries no notice.
Neither directory is part of the published crate.

## How they run

`tests/upstream_regress.rs` evaluates each `vrfy(expr, label)` assertion on its
own, so that one failure does not hide others (CLAUDE.md tells how to run
`regress.cal` whole):

- A case passes only if `expr` evaluates to `1`.
- Earlier statements of the same function are replayed as best-effort setup.
  Statements the port cannot parse are ignored, so loops and branches are not
  reproduced faithfully. A pass or fail can therefore differ from a real run.
- Cases that would run a shell or read stdin are skipped.
- `read` finds files in `lib/` and `cal/` only. A `read` just before a function
  is replayed as part of that function's setup.

`passing.txt` is the baseline (slow passes, over 1 s, are left out so that load
cannot make it flaky). `cargo test` fails if a listed case stops
passing; it does **not** require the other cases to pass.

```sh
cargo test --release --test upstream_regress -- --nocapture   # summary
UPDATE_UPSTREAM_BASELINE=1 cargo test --release --test upstream_regress
cargo test --release --test upstream_regress -- --ignored     # full parity
```

`RCALC_RAND_DIGITS` may name calc's `zrand.c`: then the cases for `rand()` pass
too. Leave it unset when updating the baseline.

The last run writes every non-passing case, with its reason, to
`target/upstream_failures.tsv`.
