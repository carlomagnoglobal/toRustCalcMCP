<!-- Made by tests/reference.rs; do not edit. -->

# toRustCalcMCP

arbitrary-precision calculator as an MCP server

```text
toRustCalcMCP --mcp
toRustCalcMCP [options] [--] [commands ...]
```

- [Description](#description)
- [Options](#options)
- [Tools](#tools)
- [Setting up a client](#setting-up-a-client)
- [Protocol](#protocol)
- [Example](#example)
- [Security](#security)
- [Authors](#authors)

## Description

With --mcp, toRustCalcMCP is a server of the Model Context Protocol: a program such as an AI assistant starts it and uses the calculator through its tools. The engine is that of rcalc, with exact integers and fractions and calc's language.

It keeps its variables, functions and settings from one call to the next, until calc\_session resets it or it stops.

## Options

### `--mcp, mcp`

serve MCP on standard input and output until the input ends; other arguments are ignored

### `anything else`

act as rcalc, with the options described in rcalc(1)

## Tools

### `calc_eval`

Evaluate an arbitrary-precision calc expression (exact rational arithmetic) and return the result.

- `digits`: Decimal digits in real mode (default 20); 1 to 10000
- `epsilon`: Precision target for irrational results
- `expression`: The expression to evaluate; required
- `mode`: Output rendering (default: real); one of real, frac, int, hex, oct, bin, sci, eng

### `calc_config`

Read or update persistent session configuration

- `action`: 'get' returns current config; 'set' updates fields; one of get, set; required
- `digits`: Decimal digits in real mode (default 20); 1 to 10000
- `epsilon`: Precision target for irrational results
- `ibase`: Input base (2-36); 2 to 36
- `mode`: Output rendering (default: real); one of real, frac, int, hex, oct, bin, sci, eng
- `obase`: Output base (2-36); 2 to 36

### `calc_functions`

List available builtin functions, optionally filtered

- `filter`: Optional case-insensitive substring filter

### `calc_session`

Reset session or get session state

- `action`: 'reset' clears all variables and restores defaults; 'state' shows current session info; one of reset, state; required

## Setting up a client

Most clients read a JSON file that says how to start each server. Give the full path if the program is not in PATH:

```text
{
  "mcpServers": {
    "calc": {
      "command": "toRustCalcMCP",
      "args": ["--mcp"]
    }
  }
}
```

## Protocol

Messages are JSON-RPC 2.0, one to a line. The methods are initialize, ping, tools/list and tools/call. A message without an id gets no answer, and an unknown method gives error -32601.

A result has the text and the same as structuredContent. A mistake in an expression is not an error of the protocol: the result has isError set and the text says what is wrong.

## Example

```text
$ echo '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":
  {"name":"calc_eval","arguments":{"expression":"2^100"}}}' |
  tr -d '\n' | toRustCalcMCP --mcp
```

## Security

calc's language can read and write files and run programs, and so can whoever calls calc\_eval, with the rights of the user who runs the server. Connect only clients that may do that.

## Authors

```text
calc was first written by David I. Bell. Landon Curt Noll maintains it, and
Ernest Bowen contributed much of its numeric work. Others are named in calc's own
help credit. calc is under LGPL-2.1: https://github.com/lcn2/calc

This port is separate Rust code under the MIT License, except for the parts
taken from calc in src/calc/, which are under calc's LGPL 2.1.
```

## See also

- [rcalc](rcalc.md)
- [rcalc-web](rcalc-web.md)
- <https://github.com/carlomagnoglobal/toRustCalcMCP>
