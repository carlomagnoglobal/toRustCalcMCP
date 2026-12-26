# Backlog

Last updated: 2026-12-25. Goal: run every feature of `calc`, keep the port's own.

## Where things stand

- Upstream: of 3,753 cases **3,751 pass, 0 fail**, 2 are skipped (949 and 950).
- `regress.cal` also runs whole, in one session, and passes. calc 2.15.1.0 itself
  crashes near case 9832 of this newer file.
- All 350 builtins of calc, its statements, config names and options are present.
- 4,245 calls of real and complex functions gave calc's result to the last digit.
- 1,682 calls of builtins with wrong arguments give what calc gives, and so
  do 646 of 650 broken programs made at random, errors and warnings included.
- All of calc's own library scripts load with the same output.
- Code and error texts taken from calc are in `src/calc/`, under LGPL-2.1.
- The CI and Release workflows are on.
- Latest release: `v0.9.1`. `v0.9.0` has no Docker image.

## Where it still differs from calc

calc 2.15.1.0, as installed, is the reference.

Small ones left:

- An element of a temporary value, as in `list(1)[0]`, may be an argument of
  `hash`; calc reports an error.
- On the command line a `local` outside functions lasts beyond its line, so
  `help $x` finds it; calc does not.
- `show global` lists the variables by name; calc in the order of its own table.
- In `read a $b`, an error while `a` runs does not keep `$b` from being read;
  calc then takes `$b` for a new command.

The examples in calc's help files were run in both programs (2,083 lines). What
still differs there is in the lists here: printed addresses, `*(p + 1)`,
`argv(0)`, `ilog(x)`, `links`, and the compiled code that
`config("trace", 8)` lists. In `rsearch(L, 4i, 4)` calc
stops with "This should not happen"; the port answers.

Cannot be matched, or would mean nothing here:

- `memsize`, `show sizes`, `opcodes`, `numbers`, `strings`, `literals`,
  `constants` and `redcdata`, `config("trace")` and some `sysinfo` names report on
  the memory, the compiled code and the source of the C program.
- `mul2`, `sq2`, `pow2` and `redc2` only choose between algorithms in calc, with
  equal results. They are kept and change nothing.

On purpose:

- The port's own forms stay: lists and matrices where calc wants a number
  (`norm(list)`, `trunc(matrix)`), `str` of any value, `push(x)`, `join(h, sep)`,
  `count(list, x)`, `fsize(name)`, `remove(name)`, `fprintf(2, ..)`, `insert`
  and `delete` of an association,
  `ilog(x)` with one argument, negative list indices, a function's name as a value, `for i = 1, 10`, several
  separate commands on the command line, `ungetc(f)` with no character.
- `argv(0)` is `rcalc`; pointers to values print as `v-ptr`, with no address.
- Outside the command line (library, MCP, web), a line runs up to an undefined
  name, results have no tab, and there is no limit on errors (`errmax`).
- `error("text")` outside the command line fails with that text.
- Recursion stops after a set depth, and results of many millions of digits are
  refused, instead of using up the memory.

Nothing to match: calc crashes on `errsym(list())`, and `xor("abc","   ")` shows
bytes from beyond its string.

## Decided (2026-12-25)

- `rand()` starts from calc's own table, copied from `zrand.c` into
  `src/calc/randtable.rs`; no file is needed.
- The four inverse versines keep calc's values.
- Arithmetic on value addresses is an error (`E_INVALID_ADDR_OP`), as in the
  latest calc.

## Behaviour changes in 0.9.0, since `v0.8.0`

- `p->x` is the element `x` of what `p` points to. `a=` or `a = 1` may stand for
  a variable that a function fills, as in `d2dms(x, deg=, min=, sec=)`.
- Adding or multiplying matrices whose sizes do not fit, inverting a singular
  one, and an operation for which an object type has no function, now stop the
  line, as in calc. They gave an error value.
- `print` writes each value before it works out the next.
- `eval` sees no locals of its caller and keeps its own; it gives the last value
  that is not null, and a failure or `quit` inside it stops the caller too.
- `copy` of a number to a block writes whole 32-bit words and counts in them.
- `ptest`, `nextcand` and `prevcand` with a skip of 0 take their bases from
  `rand`, so they change what `rand` gives next.
- `pmod` and `mmin` follow the sign of the modulus, and `pmod` `config("mod")`.
- `max`, `min` and `sum` take objects; `comb` works for large and negative
  numbers; `indices(matrix, n)` gives the indices of element n.
- `%r`, `%x`, `%e` and the like reach the numbers inside lists and matrices.
- Assigning through what is not a pointer (`*n = 6`) gives an error value.
- After `mat` or `obj` outside `global`, `local` and `static`, a comma starts an
  expression, as in `mat A[2] = {1,2}, A`.
- On the command line: a result follows a tab, except with `-p`; a line naming an
  undefined variable does not run, and a function that uses one is not defined; a
  function must declare the variables it assigns; an error ends piped input
  without `-c`; the 21st error value ends the session (`errmax`).
- `help` shows calc's own help files, through `$PAGER` on a terminal. This port's
  own help is shown by `rhelp [NAME]`; a variable may still be called `rhelp`.
- `count`, `select`, `forall` and `modify` take the name of a function as text.
- `m[]` of a matrix with dimensions is an error, as in calc; it gave the first
  element. `x.name` of a matrix or list is the element with that name's number.
- `config` and `epsilon` take only what calc takes (`epsilon` must be below 1).
- `hash()` and `sha1()` give calc's values for every type that calc hashes.
- A line with an error still declares its `static` names and `obj` types.
- On the command line `undefine` acts when its line is read, so before anything
  else on it runs, and even if the line has an error. `undefine static x` works.
- `help`, `read` and `write` take `$x` for the name in the variable `x`, and
  `read` takes several files of any form. `man` is `help`.
- `global x`, `local x` and `static x` may stand inside an expression.
- `atan2`, `hypot`, `pi` and `agd` take a negative `eps`.
- Mistakes are told in calc's words, with the file and line, and with its
  warnings, before anything on the line runs. A missing expression is null, as
  in `x = ;`.
- `read` looks in the folders of `CALCPATH` first, then beside the file that
  reads, and by default where calc is installed.
- A `static` of one file no longer shares its value with one of the same name in
  another file.
- Builtins judge null and error values as calc does: some give them back, others
  earn an error of their own. They used to come back from every builtin.
- Functions `list_print`, `mat_print`, `error_print`, `file_print`, `blk_print`,
  `nblk_print` and `octet_print` print those types, also inside a listing, as
  `NAME_print` does objects of type NAME. `precedes` sets the order for `sort`.
- `minv` gives 0 without an inverse, and its sign follows the modulus and
  `config("mod")`. A negative base counts as positive in `digit`, `digits` and
  `places`. `reverse` takes strings; `max`, `min` and `sum` of one matrix give it.
- `scan` reads the next line of what is being run, and `fgetline(files(0))` and
  the like read standard input.
- `maxscan`, `redecl_warn`, `dupvar_warn` and `ctrl_d` have an effect.
- Each value in top-level braces is shown; a top-level `return` ends its
  line, and without a `;` the next one too, as in calc.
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
  only the last and first elements count, as in `calc`).
- `acovercos`, `ahavercos`, `ahacoversin` and `ahacovercos` give `calc`'s values
  and no longer always invert their functions.
- `strcpy` and `strncpy` keep the first string's size and change it, as `calc`;
  strings echo up to their first NUL.
- `rand`, `randbit` and `srand` give calc's numbers without any setup. They used
  to need `RCALC_RAND_DIGITS`, which is no longer read. `rand()` is a 64-bit
  number, and without a seed it is the same in each session, as in calc.
  `srand(n)` returns the state before.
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

