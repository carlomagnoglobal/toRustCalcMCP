<!-- Made by tests/reference.rs; do not edit. -->

# rcalc-web

the calculator rcalc in a web browser

```text
rcalc-web
```

- [Description](#description)
- [The page](#the-page)
- [Addresses](#addresses)
- [Security](#security)
- [Authors](#authors)

## Description

rcalc-web starts a small web server on this computer and serves a page where calc's language can be typed, with the engine of rcalc behind it. Open http://localhost:8888 in a browser. Ctrl-C stops the server.

It takes no options and reads no startup files. If port 8888 is in use it stops with an error.

There is one session: every page that is open shares its variables, functions and settings, and they last until the server stops.

## The page

### `Enter`

run the line

### `Up, Down`

go through the lines that were run before

### `Ctrl-L`

clear what is shown

### `rhelp [name]`

this port's help on a topic, a command or a function, with examples; without a name, the list of topics, which can be clicked on

### `help [name], ? [name]`

calc's own help

### `Help box`

look up a name with rhelp or help without typing the command

### `Manual`

this manual and those of rcalc and toRustCalcMCP

## Addresses

### `GET /`

the page

### `GET /manual/`

the manual of rcalc

### `GET /manual/NAME.html`

the manual of rcalc, rcalc-web or toRustCalcMCP

### `POST /api/calc`

run an expression, given as JSON; the answer has success, expression, and result or error

```text
$ curl -d '{"expression": "2^100"}' http://localhost:8888/api/calc
{"expression":"2^100","result":"1267650600228229401496703205376","success":true}
```

## Security

The server listens on 127.0.0.1 only, so other computers cannot reach it. It asks for no password, and calc's language can read and write files and run programs with the rights of whoever started it.

It does not check which page a request comes from. A web site that is open in a browser on this computer could send it commands. Stop the server when it is not in use.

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
- [toRustCalcMCP](toRustCalcMCP.md)
- <https://github.com/carlomagnoglobal/toRustCalcMCP>
