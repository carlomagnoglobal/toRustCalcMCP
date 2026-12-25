# MCP server

```text
toRustCalcMCP --mcp speaks JSON-RPC 2.0, one message to a line, on standard input
and output. Its tools:

  calc_eval        expression; mode, digits and epsilon for this call only
  calc_config      action get or set; mode, digits, epsilon, ibase, obase
  calc_functions   filter: part of a name
  calc_session     action reset or state

mode is real, frac, int, hex, oct, bin, sci or eng. The session keeps variables
and functions between calls until it is reset.

  {"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
  {"jsonrpc":"2.0","method":"notifications/initialized"}
  {"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"calc_eval",
   "arguments":{"expression":"2^256"}}}

(each message on one line). A result has text and structuredContent; an error in
the expression sets isError. A message without an id gets no answer.
```
