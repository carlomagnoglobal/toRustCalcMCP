# toRustCalcMCP

[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-orange)](https://www.rust-lang.org)
[![Crates.io](https://img.shields.io/badge/crates.io-toRustCalcMCP-brightgreen)](https://crates.io/crates/toRustCalcMCP)

A Rust port of [`calc`](https://github.com/lcn2/calc), the arbitrary-precision
calculator first written by David I. Bell and maintained by Landon Curt Noll. It
works as:

- **`rcalc`** — a calc-compatible command-line calculator
- **Web REPL** — browser-based interactive calculator
- **MCP server** — JSON-RPC 2.0 over stdio for LLM/agent integration

**Three interfaces, one engine.** The numeric core uses **exact rational arithmetic**
(`num-rational` over `num-bigint`), which is the same model calc uses natively —
so `1/3 * 3` is exactly `1`, and `2^256` is computed to the last digit.

**👉 [Getting Started in 2 minutes](docs/deployment/GETTING_STARTED.md) — new to rcalc? Start here.**
**👉 [Install as Claude Desktop MCP](docs/deployment/INSTALL.md) — integrate with Claude Desktop.**

## Build

```sh
cargo build --release
# binaries:
#   target/release/toRustCalcMCP   (auto-detects MCP vs CLI)
#   target/release/rcalc           (always the CLI)
```

Optionally symlink: `ln -s toRustCalcMCP rcalc` — when argv[0] is `rcalc`,
`toRustCalcMCP` behaves as the calculator.

## CLI usage (`rcalc`)

```sh
rcalc '2^100'                 # 1267650600228229401496703205376
rcalc '1/3 + 1/6'            # 0.5
rcalc -m frac '1/3 + 1/6'    # 1/2
rcalc 'gcd(462,1071)'        # 21
rcalc 'fact(30)'            # 265252859812191058636308480000000
rcalc 'sqrt(2)'             # 1.4142135623730950488
rcalc 'isprime(1000003)' 'nextprime(1000003)'   # 1 \n 1000033
echo '3*4' | rcalc -p        # pipe mode
rcalc                        # interactive REPL (Ctrl-D to exit)
```

Flags: `-p` pipe mode, `-q` quiet, `-m real|frac|int|hex|oct|bin|sci|eng`, `-v` version, `-h` help.
Several classic calc flags (`-c -C -d -e -i -O -s -u`) are accepted and ignored.

## Web REPL usage

```sh
cargo build --release
./target/release/rcalc-web
# Open browser: http://localhost:8888
```

A modern browser-based REPL with:
- Interactive expression evaluation
- Command history (↑/↓ arrow keys)
- Syntax-highlighted output
- Full calc functionality (483 builtin names)
- Responsive design for mobile/desktop

Try it: open http://localhost:8888 and enter `2^256` or `sin(pi()/6)`.

## MCP usage

```sh
toRustCalcMCP --mcp     # speak JSON-RPC 2.0 over stdio
```

Handshake → `initialize`, then `tools/list`, then `tools/call`. See
[`docs/MCP_TOOL_SCHEMA.json`](docs/MCP_TOOL_SCHEMA.json) for the authoritative,
server-emitted schema and [`examples/mcp-config.json`](examples/mcp-config.json)
for a client registration snippet.

### Tools

| tool | purpose | key args |
|------|---------|----------|
| `calc_eval` | evaluate an expression | `expression` (req), `mode`, `digits`, `epsilon` |
| `calc_config` | get/set session precision & display | `action` (`get`/`set`), `mode`, `digits`, `epsilon` |
| `calc_functions` | list builtins | `filter` (optional substring) |

`calc_eval`'s `mode`/`digits`/`epsilon` are per-call overrides; `calc_config set`
changes them for the session.

## Language supported

Functions may have braced bodies with `return`, `local`, `global`, `if`/`else`,
`while`, `for (;;)`, `break` and `continue`. `!`, `&&`, `||`, `++`, `--` and
`+= -= *= /=` behave as in calc, as do `&`, `|`, `<<`, `>>`, `%`, `//` and
operator precedence (`-7^2` is `-49`), and `c ? a : b`. `^` with a fractional or
complex exponent gives the principal value to within epsilon. As in calc, a
braced function returns nothing unless it says `return`.

Outside all brackets, a new line ends the statement, as in `calc`: keep the body
of `if`, `while`, `for` or `else`, or its opening `{`, on the same line.

Strings take calc's operators: `+` joins, `-` joins the reverse, `*` and `/` by
a number repeat or cut, `|`, `&`, `~`, `\`, `<<`, `>>` and `#` work on the bits,
and `s[i]` reads or writes one octet.

- Operators: `+ - * /` (exact), `//` (integer divide), `%` (modulus), `^`/`**`
  (power), comparisons `== != < <= > >=` (yield `1`/`0`), unary `-`/`+`.
- Results print as in `calc`: a string in quotes (`print` shows it bare), and a
  list, matrix or association as a numbered listing. `printf`, `println` and
  `puts` add to the output and return nothing.
- Variables and assignment: `x = 7; x^2` (an assignment prints nothing, as in calc).
- User-defined functions: `define f(x) = x^2; f(5)` → `25`.
- Control flow: `if`/`else`, `while`, `for` loops, blocks with `{}`.
- Also `do`/`while`, `switch`, `quit "message"`, default parameter values,
  `/* */` comments, backslash line continuation, `~` (xor and complement),
  `` `x `` to pass a variable by reference, and `mat p.v[3]`.
- Error values as in `calc`: `x = 1/0` stores `Error E_DIVBYZERO`, which
  `iserror`, `errsym`, `==` and the operators understand. A failure that is not
  stored or compared is still reported as an error.
- As in `calc`, a call may pass fewer arguments (the rest are null) or more
  (`param(n)` reads them), and `static` variables keep their values.
- Associations take any numbers or strings as indices (`a[13]`,
  `a["x",2] = 1`); `mod`, `round`, `appr`, `%` and `//` work on each element of
  a list.
- `config()` controls printing as in `calc`: `tilde`, `tilde_space`,
  `leadzero`, `fullzero`, `fraction_space`, `outround`, and `all` to save and
  restore. Numbers cut short round halves to even. Unlike `calc`, the default is
  `0.5` rather than `.5`.
- `copy(src, dst[, ssi[, num[, dsi]]])` changes a `dst` variable in place, for
  lists, matrices and strings.
- Blocks: `blk()`, named blocks, `blkcpy` and `copy` between blocks, files,
  strings and matrices. `peek`, `poke`, `blksize` and `memread` take a block.
- Pointers: `&x`, `*p` and pointer arithmetic; `a \\ b` and `#x`.
- `calc`'s `rand()`, `randbit` and `srand`: see [calc's generator](#calcs-random-generator).
- `;`-separated statements; the value of each is printed (calc behaviour).
- Numeric literals: integers, `a/b` rationals, decimals, `1.2e-3`, `0x`/`0b`.
- Lists: `list(1,2,3); append(x,4); slice(x,1,3)`.
- Matrices: `mat A[2,2] = {1,2,3,4}; A^-1; det(A)`, up to 4 dimensions, with
  any index range (`mat v[-1:1]`) and nesting (`mat m[2][3]`). Elements are
  written `A[i,j]` or `A[[n]]` and can be assigned.
- Objects: `obj point {x,y}; obj point p = {1,2}; p.x += 3`. Functions such as
  `point_add`, `point_mul`, `point_cmp` and `point_print` define operators and
  printing.
- `read [-once] file` runs a calc script, found beside the script reading it, in
  the current directory or along `CALCPATH` (`.cal` is added if missing). This
  works over MCP too, which can already run `system()`.
- Complex numbers: `sqrt(-1)` → `i`; arithmetic with `+`, `-`, `*`, `/`.
- String literals: `"hello"; strlen(s); index(haystack, needle)`.
- **More than 480 builtin names** (calc's 350, minus 7 documented interpreter internals, plus extensions) — see implementation status below.

## Precision model

Numbers are exact rationals. Irrational results are approximated to within the
session `epsilon` (default exact `1/10^20`), exactly like calc. Transcendentals (`exp`,
`ln`, `sin`, `cos`, `tan`) are computed at arbitrary precision via Taylor series
and Newton's method. `sqrt`, `sin`, `cos`, etc. converge until term < epsilon.
`pi`/`e` are 60-digit constants. A leading `~` in real-mode output marks an
inexact (rounded/non-terminating) rendering, as in calc.

## Implementation Status — full upstream parity ✅

calc upstream (`lcn2/calc` func.c) defines 350 builtins. This port registers
343 of them, plus extensions and aliases beyond upstream (statistics, hashing,
bit tricks, system info, and more).

### Intentionally not implemented (7 interpreter internals)

These upstream names are artifacts of calc's C interpreter and are not
implemented, rather than shipping fake stubs:

`access`, `calc_tty`, `custom`, `estr`, `prompt`, `protect`, `stoponerror`

### calc's random generator

`srand(table)` with a list or matrix of 100 or more integers switches `rand`,
`randbit` and `srand` to `calc`'s subtractive 100 shuffle generator; its output
matches `calc`'s for the same table.

`calc`'s own starting table comes from RAND's *A Million Random Digits*, which
is not part of this project. To use it, put your own copy of the digits file on
disk and name it:

```bash
export RCALC_RAND_DIGITS=/path/to/digits.txt
rcalc 'x = srand(0); rand() == 0x1fe5b46fba7e069d'   # 1 if it matches calc
```

This path has not been tried against the real file, so run that check first.
Seeding with a non-zero integer also takes two constants from the file.
Without either, `rand()` is the port's own 32-bit generator.

### Known deviations from upstream

- Out-parameter builtins return values instead: `d2dm`/`d2dms` (and the g/h
  family) return `[deg, min]` / `[deg, min, sec]` lists; `quomod` returns
  `[q, r]`; `search`/`rsearch` return an index or null.
- `modify` returns a new value; `copy`, `blkcpy`, `poke` and `swap` change the
  variables they are given.
- `base()` and `base2()` select the output mode, as in `calc`; neither changes
  the input base. `sha1` hashes strings only.
- The matrix builtins also accept lists of lists, and lists and matrices keep
  negative indices for lists only.
- `#` starts a comment unless it stands mid-line directly before a value.
- Octets above 127, as `~"abc"` makes, print as UTF-8 characters; calc writes
  the raw bytes.
- Associative arrays list their keys in sorted order.
- `free*()` are no-ops: nothing is cached, values are computed on demand.

### Full language features

- ✅ User-defined functions (`define name(params) = expr`), higher-order
  builtins (`select`/`forall`/`modify` call function values)
- ✅ Control flow (`if`/`else`, `while`, `for` loops)
- ✅ Variables and scoping
- ✅ Lists and indexing (0-based, negative indices supported)
- ✅ Complex numbers with full arithmetic
- ✅ String literals and a complete string-function suite
- ✅ Base conversion (2-36 through `config`), and calc's output modes
- ✅ Arbitrary-precision arithmetic (exact rationals; exact 1/10^20 epsilon)
- ✅ File loading (`-f filename`), file I/O builtins, REPL, pipe mode

### Upstream test suite

The original `calc` tests (`regress.cal` and `test*.cal`) are vendored in
[`tests/upstream/`](tests/upstream/README.md). Of 3,753 `vrfy` assertions, 3,582
currently pass in a release build, so "parity" here refers to builtin **names**,
not behaviour or the scripting language.

## Scope — Architecture & Design

calc upstream is ~92,000 lines of C with ~350 builtins and a full,
Turing-complete scripting language. This port is a faithful **core**, structured
for incremental, additive expansion:

- ✅ **Exact-rational numeric engine** — matches calc's native model
- ✅ **Complete lexer/parser** — handles the full expression syntax
- ✅ **Tree-walk evaluator** — with user-defined functions, control flow, scoping
- ✅ **Builtin registry** — extensible function map with auto-cataloging
- ✅ **CLI & MCP server** — two front-ends, one engine
- 🔄 **Incremental builtins** — each category slots in cleanly without rework

The architecture is stable; adding more functions is straightforward.

## In honor of calc

calc was initially written by **David I. Bell**. **Landon Curt Noll** maintains
it, and **Ernest Bowen** contributed much of its numeric work and help text, with
others credited in `calc help credit`. This port exists because of their work.

The aim of the port is to run every feature of calc, and to add features of its
own on top. It is not there yet: [`BACKLOG.md`](BACKLOG.md) lists what is missing.

## License

This port is released under the [MIT License](LICENSE).

The original [`calc`](https://github.com/lcn2/calc) is licensed under LGPL-2.1,
and the MIT License does not cover it. Its test suite, vendored in
`tests/upstream/`, keeps calc's licenses (see `tests/upstream/COPYING-LGPL`).
