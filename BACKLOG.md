# Backlog

Last updated: 2026-12-24. Goal: pass the upstream `calc` tests in `tests/upstream/`.

## Where things stand

- Upstream: **3,169 of 3,753** pass in release, 582 fail, 2 are skipped.
- `calc-compat-12` is merged (PR #15): blocks, pointers, more error values and
  `calc`'s `rand()`. CI passed on the PR, macOS included.
- `calc-compat-11` is merged (PR #14): association indexing, `mod` over lists,
  `config()`'s printing items and in-place `copy()`.
- `calc-compat-10` is merged (PR #13): error values, `static`, `param` and the
  operators the library files needed. CI on `main` passed for it, macOS
  included.
- All 61 library files in `tests/upstream/lib` load.
- Latest release: `v0.8.0`. The 0.9.0 version bump is on `main`, not tagged.

## Start here

1. Refresh the failure list:
   `cargo test --release --test upstream_regress` writes
   `target/upstream_failures.tsv`.
2. `calc -p` is installed and is the reference for expected values.
3. Debug runs on a busy machine can time out on cases near `regress.cal` 3000
   (run at `epsilon(1e-100)`); regenerate the baseline on an idle one.

## Next, in order

All 582 failures, sorted on 2026-12-24. Causes marked * were confirmed by
running them; the rest are read off the error messages and test source.

**Gaps in the port: about 310**

| Cases | Cause | Where |
|------:|-------|-------|
| 35 | `(++a)++`, `(a = ..)--` and the cases that follow from them | `test_newop` |
| 24 | `ptest` with 1 or 3 arguments, and `ptest nextcand prevcand pix isprime` on large numbers | `test_prime`, `test_bignums` |
| 19* | `aversin avercos aexcsc ..` of complex or out-of-domain values; last digits of `crd`, `log` | precision loops |
| 18* | `push pop insert remove append delete` on a list variable | `test_list` |
| 13* | `exp`/`ln` at `epsilon(1e-100)`: timeouts and wrong last digits | precision loops |
| 13* | `poly` of lists (several variables) | `test_poly` |
| 13 | `c ? a : b = x`, `a \|\| b = x`, object initialisers | `test_commaeq` |
| 11 | `sha1` and `hash` of non-strings (see below) | `test_sha1` |
| 10* | an assignment does not set `.` | savedot tests |
| 9 | `fscanf` formats `%r %[..] %* %n %3c` | `test_fileops` |
| 15 | pointers to numbers and strings (`&*a`), a few pointer one-offs | `test_ptr` |
| 6* | `param(n)` as something to assign to | `g_param`, `h_param` |
| 6 | matrix initialisers into objects and locals | `test_objmat` |
| ~100 | smaller sections, mostly not examined: globals in functions 9, `search` on files 6, powers of `1/0` and complex timeouts 6, error values 6, config 5, others under 5. Includes `char(-1) == char(255)`* and `matfill(B = A, x)`* | |

Start with list operations, `.`, `poly` and `char`: about 45 cases, each with a
confirmed cause.

**Not gaps in the port: about 270**

| Cases | Why |
|------:|-----|
| 181 | need `random()` or RAND's digits |
| ~94 | the upstream runner: values assigned at the top level of an earlier section are missing (mostly `mat_*`, 36) |
| 22 | `E_INVALID_ADDR_OP`, which `calc` 2.15.1.0 does not give either; the four `aco`/`aha` versines that follow `calc help` |
| 16 | builtins left out on purpose (`memsize name calclevel inputlevel calcpath`) and two skipped `system` cases |

The runner is worth fixing first if the count matters: it needs to keep the
top-level statements of a file, not just its declarations.

## Needs your decision

- **`rand()` with `calc`'s default table:** works from the user's own copy of
  RAND's digits file (`RCALC_RAND_DIGITS`), untried against the real file.
  Check `srand(0); rand() == 0x1fe5b46fba7e069d`, then the seeded cases
  (`regress.cal` 1521 on); the two seed constants are picked from the file by
  the rules in `help rand`.
- **`random()` like `calc`:** its default modulus is only in `calc`'s LGPL source,
  so it cannot be reproduced under the port's MIT license.
- **`sha1` of numbers and `hash()`:** both depend on `calc`'s internal encoding,
  which is not documented. Only strings are hashed.

## Behaviour changes since `v0.8.0`

- `blk()` gives a block, not an id number; `peek`, `poke`, `blksize` and
  `memread` take a block, and `blkcpy` takes `calc`'s arguments.
- `copy` and `swap` change the variables they are given.
- A braced function returns nothing unless it says `return`.
- Strings take `calc`'s operators and `s[i]`; `""` and all-NUL strings are
  false; a string prints up to its first NUL; `size` counts every octet.
- `avg` takes lists; `dp` and a leading `/` are new.
- `cfappr` follows `calc`: its second argument is an error bound or a largest
  denominator, defaulting to epsilon (it defaulted to denominator 1000000),
  and it takes a rounding mode.
- `getenv` of an unset variable and `sleep` return null; `putenv` returns 0.
- An octet of a block is passed to a function by reference.
- `d2dm`, `d2dms`, `g2gm`, `g2gms`, `h2hm` and `h2hms` store into variables
  when given them; `d2r`, `r2d`, `g2r` and `r2g` multiply by pi exactly.
- `config()` knows `calc`'s other items; `mod`, `quo`, `quomod`, `round`,
  `appr` and `cfsim` change how those round.
- Printing rounds exact halves to even.

For the release notes:

- Assignments print nothing.
- `base()` gets and sets the output mode and returns the previous one; it no
  longer sets the input base, and `base(i, o)` is gone. `-m int` rounds to even
  and marks inexact values with `~`.
- `sha1` returns a hash state; `sha1(sha1(s))` is the number. `ishash` is 0 for
  associative arrays.
- `substr` counts from 1; `segment(x,n[,m])` returns elements n to m.
- `mod`, `quo`, `round`, `lcm`, `highbit`, `popcnt`, `digit` follow `calc` for
  negative and fractional arguments.
- `fputstr` writes a NUL; `fgetstr` reads to one.
- File modes `r+ w+ a+ b`; `fgetc` returns a character.
- `factor(n)` returns the smallest prime factor; `factors(n)` returns the list.
- `^` and `power()` with fractional or complex exponents are now accurate to
  epsilon (they used floating point or failed).
- `search`/`rsearch` take `calc`'s arguments and search strings and files too;
  `rsearch(list, x, c)` and `size()` of non-lists follow `calc`.
- `cmp` of complex numbers returns a complex sign, and of unordered values null.
- `print` keeps the space for a null value.
- A string result is quoted, and lists, matrices and associations print as
  `calc`'s listing, over MCP too. `printf`, `println` and `puts` return null and
  their text is part of the result instead of going to standard output.
- A failure that a script assigns or compares becomes an error value
  (`x = 1/0` no longer fails). `error(n)` and `error("E_..")` give such a
  value; `errsym` names codes; `iserror` returns the code.
- Calls may pass fewer or more arguments than a function has parameters;
  `param(n)` is new. `static` variables now persist.
- `~` is xor and complement; adjacent string literals join; `` `x `` passes by
  reference.
- Associations are indexed like `calc`'s; `indices` returns numbers or strings
  as stored, and `mod`, `round`, `bround`, `appr`, `%`, `//` accept lists.
- `newerror` also takes a message alone, and then returns an error value; `ismult(x, 0)` answers instead of
  failing; `det` of an object matrix that tests false is `0`.
- `quit`, `abort`, `do`, `switch`: now statements.
- `mat`, `obj`, `static`, `read`: `mat`, `obj` and `read` followed by a name are
  now statements.

## Earlier behaviour changes not yet reviewed

- Functions no longer see their caller's local variables.
- `isdefined` reports functions (1 builtin, 2 user), no longer variables.
- Recursion errors after 512 calls; all binaries run on a larger stack.
- `appr` defaults to ties-to-even like `calc` (`appr(2.5,1)` was `3`, now `2`).
- `scale(x,n)` is `x * 2^n` and needs both arguments; it used to round to `n` decimals.
- `fopen` returns a file value shown as `file(3)`, no longer the number `3`.
- `euler` and `sizeof` return different (now `calc`-matching) values.
- 0.9.0: functions accept a trailing `eps`; `.` is the last result.
- `acovercos`, `ahacoversin`, `ahavercos` and `ahacovercos` follow `calc help`,
  but `calc` itself returns different values.
- 0.8.0: `+=` and friends group to the left, `--(expr)` is a
  decrement, and `cfsim`'s second argument is a rounding mode, and `fprintf`
  formats its second argument.
- 0.7.0: `010` is octal (8), strings process `\\` escapes, `dm2d` and
  friends wrap to one turn, `str(1/3)` gives 20 digits, `printf` honours width.

