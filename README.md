# toRustCalcMCP

[![License](https://img.shields.io/badge/license-MIT%20AND%20LGPL--2.1-blue)](LICENSE)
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

The options are calc's (`rcalc -h` lists them). `-q` skips the startup files,
`-p` reads commands from standard input, `-c` goes on after an error, `-i` reads
input after the commands, and `-m 0..7` limits what scripts may do. `-m frac` (or
`real int hex oct bin sci eng`) is the port's own and sets the output mode.

As in calc, a result follows a tab, except with `-p`. A line that names an
undefined variable does not run at all; over MCP and in the web REPL it runs up
to that name.

## Web REPL usage

```sh
cargo build --release
./target/release/rcalc-web
# Open browser: http://localhost:8888
```

A modern browser-based REPL with:
- Interactive expression evaluation
- Command history (↑/↓ arrow keys)
- Full calc functionality (about 500 builtin names)
- Responsive design for mobile/desktop

Try it: open http://localhost:8888 and enter `2^256` or `sin(pi()/6)`.

The page has light and dark colours (or those of the system), can use the full
width of the screen, and is in English, French, Spanish, Portuguese, Italian,
German and Hebrew. Help and error texts are in English. It completes names as you
type and lists every function with its help.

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
| `calc_session` | reset the session, or show its state | `action` (`reset`/`state`) |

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
  restore. Numbers cut short round halves to even.
- `copy(src, dst[, ssi[, num[, dsi]]])` changes a `dst` variable in place, for
  lists, matrices and strings.
- Blocks: `blk()`, named blocks, `blkcpy` and `copy` between blocks, files,
  strings and matrices. `peek`, `poke`, `blksize` and `memread` take a block.
- Pointers: `&x`, `*p` and pointer arithmetic; `a \\ b` and `#x`.
- `calc`'s `rand()`, `randbit` and `srand`: see [calc's generator](#calcs-random-generator);
  `random()`, `randombit` and `srandom`, its Blum generator.
- `;`-separated statements; the value of each is printed (calc behaviour).
- Numeric literals: integers, `a/b` rationals, decimals, `1.2e-3`, `0x`/`0b`.
- Lists: `list(1,2,3); append(x,4); slice(x,1,3)`.
- Matrices: `mat A[2,2] = {1,2,3,4}; A^-1; det(A)`, up to 4 dimensions, with
  any index range (`mat v[-1:1]`) and nesting (`mat m[2][3]`). Elements are
  written `A[i,j]` or `A[[n]]` and can be assigned.
- Objects: `obj point {x,y}; obj point p = {1,2}; p.x += 3`. Functions such as
  `point_add`, `point_mul`, `point_cmp` and `point_print` define operators and
  printing.
- `list_print`, `mat_print`, `error_print` and so on change how those types
  print, and `precedes` how `sort` orders, as in calc.
- `read [-once] file` runs a calc script, found along `CALCPATH`, beside the
  script reading it or in the current directory (`.cal` is added if missing). This
  works over MCP too, which can already run `system()`.
- `help NAME` shows calc's own help on 390 topics; `rhelp` shows this port's
  own, with examples: `rhelp`, `rhelp usage`, `rhelp sin`, or `rhelp prime` to find functions.
  Both work in `rcalc`, the MCP server and `rcalc-web`.
- Every [function](docs/functions/README.md) and [command](docs/commands/README.md) has
  a page with examples.
- The manuals of `rcalc`, `rcalc-web` and `toRustCalcMCP` come in three forms:
  - in a browser: `/manual/` of `rcalc-web`, or open `docs/man/rcalc.html`;
  - Markdown: [rcalc](docs/man/rcalc.md), [rcalc-web](docs/man/rcalc-web.md),
    [toRustCalcMCP](docs/man/toRustCalcMCP.md);
  - `man rcalc`, once installed:
    `install -Dm644 -t ~/.local/share/man/man1 docs/man/*.1`.
- Complex numbers: `sqrt(-1)` → `i`; arithmetic with `+`, `-`, `*`, `/`.
- String literals: `"hello"; strlen(s); index(haystack, needle)`.
- **About 500 builtin names**: calc's 350 and the port's own.

## Precision model

Numbers are exact rationals. Irrational results are approximated to within the
session `epsilon` (default exact `1/10^20`), exactly like calc. Transcendentals (`exp`,
`ln`, `sin`, `cos`, `tan`) are computed at arbitrary precision, with calc's steps
and working precision, so that the last digit is calc's too. A leading `~` in real-mode output marks an
inexact (rounded/non-terminating) rendering, as in calc.

## Implementation status

All 350 builtins, all statements, types, settings and command-line options of
calc are present, and about 150 more builtins beyond them (statistics, hashing,
bit tricks, system information and others).

### calc's random generator

`rand`, `randbit` and `srand` are calc's subtractive 100 shuffle generator, with
calc's starting table: they give the numbers calc gives, from the start and after
any seed. The table is in `src/calc/randtable.rs`, under calc's license.

```bash
rcalc 'x = srand(0); rand() == 0x1fe5b46fba7e069d'   # 1, as in calc
```

`srand(table)` takes a table of your own: a list or matrix of 100 or more integers.

### Differences from calc

- The matrix builtins also accept lists of lists, and lists accept negative
  indices.
- Several builtins take more forms than in calc, and a function's name can stand
  for the function (`select(L, f)`).
- [`BACKLOG.md`](BACKLOG.md) has the full list.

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
[`tests/upstream/`](tests/upstream/README.md). Of 3,753 `vrfy` assertions 3,751 pass and 2 are
skipped. `regress.cal` also runs whole in `rcalc` and passes.

## In honor of calc

calc was initially written by **David I. Bell**. **Landon Curt Noll** maintains
it, and **Ernest Bowen** contributed much of its numeric work and help text, with
others credited in `calc help credit`. This port exists because of their work.

The aim of the port is to run every feature of calc, and to add features of its
own on top. [`BACKLOG.md`](BACKLOG.md) lists where it still differs.

## License

This port's own code is released under the [MIT License](LICENSE).

The original [`calc`](https://github.com/lcn2/calc) is licensed under LGPL-2.1,
and the MIT License does not cover it. [`src/calc/`](src/calc/) holds code,
error messages and help files taken from calc and is under LGPL-2.1 (see
`src/calc/COPYING-LGPL`), so the crate as a whole is `MIT AND LGPL-2.1-only`.
calc's test suite, in `tests/upstream/`, keeps calc's licenses too.
