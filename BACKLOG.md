# Backlog

Last updated: 2026-12-25. Goal: pass the upstream `calc` tests in `tests/upstream/`.

## Where things stand

- Upstream: **3,582 of 3,753** pass in release, 169 fail, 2 are skipped. Three of the
  passes (5350, 5366, 5367) match one random bit of `calc`'s by chance and are
  kept out of the baseline.
- Branch `calc-compat-18` holds the latest fixes; it is not pushed or merged.
- GitHub workflows CI and Release are disabled until January 2027, so PRs #19 to
  #21 and this branch have not been built on macOS.
- All 61 library files in `tests/upstream/lib` load.
- Latest release: `v0.8.0`. The 0.9.0 version bump is on `main`, not tagged.

## Start here

1. Refresh the failure list:
   `cargo test --release --test upstream_regress` writes
   `target/upstream_failures.tsv`.
2. `calc -p` is installed and is the reference for expected values.
3. Debug runs on a busy machine can time out; regenerate the baseline on an
   idle one.

## What still fails

**Gaps in the port: 12**

| Cases | Cause |
|------:|-------|
| 11 | addresses of numbers and strings (`&*a`), which depend on how `calc` shares and frees values |
| 1 | 8703 runs `set8700.line`, which needs `protect()`, and `7 # 9` with spaces (the port reads `# ` as a comment) |

**Not closable as things are: 157**

| Cases | Why |
|------:|-----|
| 141 | need the exact numbers of `random()`, or RAND's digits |
| 9 | `sha1` of non-strings |
| 5 | `E_INVALID_ADDR_OP`, which `calc` 2.15.1.0 does not give either |
| 1 | `cos(6, 1e-10)`, whose expected last digit is `calc`'s own rounding error |
| 1 | the text of `calc`'s error messages, which is in its LGPL source |

## Needs your decision

- **The four versines** now give `calc`'s values, which for much of the range do
  not invert their functions (`calc help` says they do). Reverting the commit
  "Give calc's values for acovercos, .." restores true inverses and fails 11
  cases.
- **`E_INVALID_ADDR_OP`:** the tests reject all arithmetic on value addresses,
  which `calc` 2.15.1.0 and upstream's `sumtimes.cal` both use. The port keeps
  allowing it.
- **`rand()` with `calc`'s default table:** works from the user's own copy of
  RAND's digits file (`RCALC_RAND_DIGITS`), untried against the real file.
  Check `srand(0); rand() == 0x1fe5b46fba7e069d`, then the seeded cases
  (`regress.cal` 1521 on); the two seed constants are picked from the file by
  the rules in `help rand`.
- **`random()` like `calc`:** `rand` and `random` take `calc`'s ranges, but from
  the port's own generator. `calc`'s default modulus is only in `calc`'s LGPL source,
  so it cannot be reproduced under the port's MIT license.
- **`sha1` of numbers:** depends on `calc`'s internal encoding, which is not
  documented, and searches against `calc`'s output did not find it. Only strings
  are hashed; a made-up encoding would pass 7205 and 7206 with wrong digests.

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
- `memsize name calclevel inputlevel calcpath saveval` are new; `free(a, b)`
  clears variables; `files(n)` gives the file, not its name.
- `strprintf("%r", ..)` of a complex number gives both parts as fractions.
- Outside all brackets, a new line right after `if (..)`, `while (..)`,
  `for (..)` or `else` gives an empty body, as in `calc`; put the body or its
  `{` on the same line.
- Any value can index an association.
- Complex results of the inverse sines, cosines and their relatives (with
  `asinh`, `acosh`) are rounded step by step at `eps`, as `calc`. They can be off
  by more than `eps` where before they were accurate.
- `hash()` gives `calc`'s values for strings, numbers, null and lists (of a list,
  only the last and first elements count, as in `calc`); other types do not match.
- `acovercos`, `ahavercos`, `ahacoversin` and `ahacovercos` give `calc`'s values
  and no longer always invert their functions.
- `strcpy` and `strncpy` keep the first string's size and change it, as `calc`;
  strings echo up to their first NUL.
- `rand` and `random` take a range; `seed()` and negative `randombit` work as in
  `calc`; `srandom` gets, sets and returns the generator state (it was an alias
  of `seed`).
- `d2dm`, `d2dms`, `g2gm`, `g2gms`, `h2hm` and `h2hms` store into variables
  when given them; `d2r`, `r2d`, `g2r` and `r2g` multiply by pi exactly.
- `config()` knows `calc`'s other items; `mod`, `quo`, `quomod`, `round`,
  `appr` and `cfsim` change how those round.
- Printing rounds exact halves to even.
- `rm` returns null and takes `-f` and several names; `freopen` and `fprintf`
  return null.
- `sqrt` rounds as `calc` does and takes `eps` and a rounding mode.
- Comparing complex numbers gives 0 or 1 instead of failing.
- `x op= y` evaluates `y` first.
- A `static` outside functions is bound when the code is read, as in `calc`.
- Loops print nothing; `fscanf` with variables stores into them.
- What `1/0` gives counts as infinite: a number over it is 0.
- `ssq` sums matrix squares; `{..}` fills a variable element by element.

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
- All the inverse versines take complex and out-of-range arguments.
- 0.8.0: `+=` and friends group to the left, `--(expr)` is a
  decrement, and `cfsim`'s second argument is a rounding mode, and `fprintf`
  formats its second argument.
- 0.7.0: `010` is octal (8), strings process `\\` escapes, `dm2d` and
  friends wrap to one turn, `str(1/3)` gives 20 digits, `printf` honours width.

