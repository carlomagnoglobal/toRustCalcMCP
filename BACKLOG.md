# Backlog

Last updated: 2026-12-25. Goal: run every feature of `calc`, keep the port's own.

## Where things stand

- Upstream: of 3,753 cases **3,751 pass, 0 fail**, 2 are skipped (949 and 950)
  with `RCALC_RAND_DIGITS` naming calc's `zrand.c`. Without that file 3,702 pass
  and 49 fail, all for want of `rand()`'s default table.
- `regress.cal` also runs whole, in one session, and passes. calc 2.15.1.0 itself
  crashes near case 9832 of this newer file.
- All 350 builtins of calc, its statements, config names and options are present.
- 4,245 calls of real and complex functions gave calc's result to the last digit.
- Code and error texts taken from calc are in `src/calc/`, under LGPL-2.1.
- Branch `calc-full-features`, not pushed. Workflows are off until January 2027.
- Latest release: `v0.8.0`; 0.9.0 is not tagged.

## Where it still differs from calc

calc 2.15.1.0, as installed, is the reference.

Not done yet:

- Compile errors other than undefined names have the port's own wording, and
  errors in a file do not give its name and line number. Nor are there calc's
  warnings, such as "Constant before comma operator".
- `Element "a" is undefined` comes only when the line runs, not before.
- `files(0)` does not give the position of standard input, output and error.
- `scan` drops the rest of the last line it reads.
- These settings are kept but change nothing: `maxscan`, `trace`, `mul2`, `sq2`,
  `pow2`, `redc2`, `redecl_warn`, `dupvar_warn`, `ctrl_d`. The four sizes only
  choose between algorithms in calc, with equal results.
- Cannot be matched: `memsize`, `show sizes`,
  `opcodes`, `numbers`, `strings`, `literals`, `constants` and `redcdata`, and
  some `sysinfo` names, report on the memory and source of the C program.

On purpose:

- The port's own forms stay: lists and matrices where calc wants a number,
  negative list indices, a function's name as a value, `for i = 1, 10`, several
  separate commands on the command line, `ungetc(f)` with no character.
- `argv(0)` is `rcalc`; pointers to values print as `v-ptr`, with no address.
- Outside the command line (library, MCP, web), a line runs up to an undefined
  name, results have no tab, and there is no limit on errors (`errmax`).
- `error("text")` outside the command line fails with that text.
- Recursion stops after a set depth, and results of many millions of digits are
  refused, instead of using up the memory.

Nothing to match: calc crashes on `errsym(list())`, and `xor("abc","   ")` shows
bytes from beyond its string.

## Needs your decision

- **`rand()`'s default table:** it is built from RAND's digits, so it is not in
  the repository, by your rule. Keep reading the user's copy?
- **The four versines** give calc's values, which for much of the range do not
  invert their functions, though `calc help` says they do. Keep them?
- **`E_INVALID_ADDR_OP`:** the port follows newer upstream, which rejects
  arithmetic on value addresses; calc 2.15.1.0 allows it. Upstream's tests want
  the newer behaviour.

## Behaviour changes since `v0.8.0`

- On the command line: a result follows a tab, except with `-p`; a line naming an
  undefined variable does not run, and a function that uses one is not defined; a
  function must declare the variables it assigns; an error ends piped input
  without `-c`; the 21st error value ends the session (`errmax`).
- Each value in top-level braces is shown; a top-level `return` ends its line.
- `-q`, `-p`, `-m 0..7` and the other options mean what they do in calc.
- `##` starts a comment to the end of the line; a lone `#` is calc's operator.
- Last digits of logarithms, arctangents, powers, roots and all functions of
  complex numbers are calc's, which can be one off the nearest. Quotients such as
  the complex `tan` are no longer rounded, as in calc. `power(x, n)` is rounded
  even for whole `n`; `x^n` stays exact.
- `swap(1, 2)` is an error; it gave a list. `xor` takes strings.
- `freeglobals()` keeps the names, as null; `system()` returns the raw status.
- `printf` takes only calc's flags, and an unknown letter prints as itself.
- `ungetc(f, c)` puts back `c` and returns null.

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

