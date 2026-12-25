# CLAUDE.md — project guide for Claude Code

How to work in this repo: what it is, how to build and test it, how the code is
laid out, and the rules that must not break. Open work is in
[`BACKLOG.md`](BACKLOG.md); user-facing scope is in [`README.md`](README.md).
Keep finished-work history out of this file: git has it.

---

## 1. What this project is

`toRustCalcMCP` is a Rust port of [`calc`](https://github.com/lcn2/calc)
(the arbitrary-precision calculator first written by David I. Bell and maintained
by Landon Curt Noll). The aim is **every calc feature, plus this port's own
extensions**. One engine, three binaries:

- **`rcalc`** — a calc-compatible command-line calculator.
- **`toRustCalcMCP --mcp`** — an MCP server speaking JSON-RPC 2.0 over stdio.
- **`rcalc-web`** — a web REPL (`src/bin_web.rs`).

The port has all 350 of calc's builtins plus its own extensions. It
passes the whole upstream test suite; `BACKLOG.md` lists where it still differs from calc.

---

## 2. Build, run, test

Needs Rust **1.95+** (`rust-version` in `Cargo.toml`); do not use newer std APIs.
`Cargo.lock` is committed, so prefer `--locked`.

```sh
cargo build --release
./target/release/rcalc '2^100'
./target/release/rcalc -m frac '1/3 + 1/6'   # 1/2
echo '3*4' | ./target/release/rcalc -p        # pipe mode
./target/release/toRustCalcMCP --mcp          # MCP server

cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib --test integration --test mcp   # fast
cargo test                                        # adds the upstream suite
cargo test --release --test upstream_regress -- --nocapture   # prints the counts
```

**MCP smoke test:**

```sh
printf '%s\n' \
 '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
 '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
 '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
 '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"calc_eval","arguments":{"expression":"2^256"}}}' \
 | ./target/release/toRustCalcMCP --mcp
```

Expect `id:3` to give the exact 78-digit value. Notifications get **no** reply.

### The upstream suite

See `tests/upstream/README.md`. Each run rewrites `target/upstream_failures.tsv`.
After a fix, regenerate the baseline with
`UPDATE_UPSTREAM_BASELINE=1 cargo test --test upstream_regress`, then check that
no line was dropped.

`regress.cal` also runs whole, which finds what single cases do not:

```sh
CALCPATH=.:CALC/cal rcalc -q -d 'read regress.cal'
```

`CALC` is a checkout of calc, as `gvec.cal` is not vendored here. The script
writes files, so run it in a copy of `tests/upstream/cal`. `tests/scripts/` holds
scripts whose expected output came from calc itself; add to it when you match a
detail of calc.

---

## 3. Architecture

Pipeline: **lexer → parser (AST) → eval** over a shared `Interp`. The CLI, MCP
server and web REPL are wrappers around `Interp::eval_render`.

| file in `src/` | responsibility |
|------|----------------|
| `lexer.rs`, `parser.rs` | tokens and a Pratt parser. Outside all brackets a new line ends a statement, as in calc |
| `eval.rs` | tree-walking `Interp`: scopes, user functions, control flow |
| `value.rs` | the `Value` enum and how each value prints |
| `number.rs` | `Num = BigRational`: parsing, powers, roots, series, rounding. **Start here for precision work** |
| `calc/` | **LGPL-2.1**, taken from calc: complex functions, logarithm, arctangent, powers, error texts; the check of a command before it runs (`syntax.rs`), what builtins say of wrong arguments (`arguments.rs`), `sort.rs`, the tables `rand()` starts from (`randtable.rs`), what hashes take of the settings (`settings.rs`), and calc's help files, unchanged (`help/`, `help.rs`) |
| `ratio.rs`, `fixed.rs`, `special.rs` | the `Num` type and its arithmetic; sine, cosine and exponential; special functions |
| `input.rs` | runs a source command by command: `calc/syntax.rs` checks each first. Standard input |
| `argcheck.rs` | which numbered error arguments earn |
| `builtins.rs` | the builtins, their registration and `catalog()` |
| `matrix.rs`, `block.rs`, `place.rs` | `mat`/`obj`, `blk()`, assignable places and pointers |
| `octets.rs`, `scan.rs` | calc's strings and `fscanf` formats |
| `errors.rs` (`errnames.txt`), `rand.rs`, `blum.rs` | calc's error values; calc's `rand()` and `random()` |
| `sha1.rs`, `assoc.rs`, `clock.rs`, `custom.rs`, `show.rs` | hash states; associations; times; `custom()`; `show` |
| `config.rs`, `help.rs` | session settings; help topics |
| `reference.rs` (`examples.txt`) | every command and function with examples, for `rhelp` and the pages |
| `manual.rs` (`manual.html`) | the manuals of the three programs as man page, HTML and Markdown |
| `cli.rs`, `mcp.rs`, `main.rs`, `bin_rcalc.rs`, `bin_web.rs` | front-ends |
| `../web/` | the page of `rcalc-web`, in plain HTML, CSS and JavaScript; its texts in every language are in `lang.json` |

The MCP server has four tools: `calc_eval`, `calc_config`, `calc_functions`,
`calc_session`. Each returns `structuredContent` alongside its text.

---

## 4. Rules (do not break)

- **Exactness first.** `+ - * / // % ^`(integer) on integers and rationals stay
  exact, with no f64. Only irrational results approximate, to `cfg.epsilon`
  (default exactly `1/10^20`).
- **calc is the reference.** Check behaviour against an installed `calc`
  (`calc -q -p`, `calc help NAME`). Where it rounds less accurately than it
  could, the port follows it (complex inverse sines and cosines, for example).
- **Licence: this port is MIT; calc is LGPL-2.1.** The owner allows copying from
  calc where compatibility needs it. Whatever is copied or translated goes in its
  own file under `src/calc/`, with calc's copyright notice, where it came from
  and that it was changed. Everything else stays free of calc's code and text;
  single values may be used with a comment naming their source. Keep the credit
  to calc's authors. The files under `tests/upstream/` keep their own
  licences: **do not edit them**.
- `rand()`'s tables come from calc's `zrand.c` and stay in
  `src/calc/randtable.rs`. Nothing else of RAND's book belongs here.
- **Errors are `Result<_, String>`** with lowercase, readable messages. No panics
  on user input.
- **MCP wire format is fixed:** newline-delimited JSON-RPC 2.0; `tools/call`
  returns `{content:[{type:"text",text}], isError}`; requests without `id` get no
  response; unknown method is `-32601`.
- Comments in English; doc-comment public items.

### Adding a builtin

1. In `builtins.rs`, write
   `fn f_foo(it: &mut Interp, a: &[Value]) -> Result<Value, String>`.
2. Check arity with `argc`/`argc_range`; read arguments with `n(..)`/`int(..)`.
3. Add it to `register` **and** add a `catalog()` row (keeps help,
   `calc_functions` and the docs in step).
   Give it an example in `src/examples.txt` and run
   `UPDATE_REFERENCE=1 cargo test --test reference`, which writes the results,
   `docs/functions/`, `docs/commands/` and `docs/man/`. Check the results. Also
   run it after changing a topic, `manual.rs`, `mcp.rs` tools or the version.
4. Add a test in `tests/integration.rs`.

---

## 5. Design decisions worth knowing

- **Exact rationals** (`num-rational` over `num-bigint`) are calc's own number
  model, and keep the build pure Rust with no GMP.
- **One source, several binaries:** `main.rs` picks MCP or CLI (`--mcp`/`mcp`, or
  the program name `rcalc`); `bin_rcalc.rs` is a CLI-only shim.
- **Builtins are function pointers in a map** with a parallel `catalog()`.

---

## 6. Regenerating the MCP schema doc

`docs/MCP_TOOL_SCHEMA.json` is generated from the running server so it can't drift.
After editing tools in `mcp.rs`:

```sh
printf '%s\n' \
 '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
 '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
 | cargo run --quiet --bin toRustCalcMCP -- --mcp \
 | python3 - <<'PY'
import sys, json
init=tools=None
for ln in sys.stdin:
    ln=ln.strip()
    if not ln: continue
    o=json.loads(ln)
    if o.get("id")==1: init=o["result"]
    if o.get("id")==2: tools=o["result"]
doc={"protocolVersion":init["protocolVersion"],"serverInfo":init["serverInfo"],
     "capabilities":init["capabilities"],"toolsListResult":tools}
open("docs/MCP_TOOL_SCHEMA.json","w").write(json.dumps(doc,indent=2)+"\n")
print("regenerated:",len(tools["tools"]),"tools")
PY
```

---

## 7. Definition of done for any change

- [ ] `cargo build` and `cargo build --release` succeed.
- [ ] `cargo fmt`, `clippy -D warnings` and `cargo test` are clean; new behaviour
      has a test.
- [ ] CLI smoke (`rcalc '2^100'`, `-m frac`, pipe) and the MCP smoke test work;
      schema regenerated if tools changed (§6).
- [ ] `BACKLOG.md` and `README.md` updated.
- [ ] Exactness intact; no panics on bad input.
