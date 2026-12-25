<!-- Made by tests/reference.rs; do not edit. -->

# rcalc-web

the calculator rcalc in a web browser

```text
rcalc-web
```

- [Description](#description)
- [The page](#the-page)
- [Appearance](#appearance)
- [Addresses](#addresses)
- [Security](#security)
- [Authors](#authors)

## Description

rcalc-web starts a small web server on this computer and serves a page where calc's language can be typed, with the engine of rcalc behind it. Open http://localhost:8888 in a browser. Ctrl-C stops the server.

It takes no options and reads no startup files. If port 8888 is in use it stops with an error.

There is one session: every page that is open shares its variables, functions and settings, and they last until the server stops.

## The page

### `Enter`

run what is typed

### `Shift-Enter`

start a new line, as for a function

### `Tab`

complete the name being typed; the names that fit are shown above, and the arrows choose among them

### `Up, Down`

go through what was run before, also on earlier visits

### `Ctrl-L`

clear what is shown; variables stay

### `Edit, Copy`

beside each line: type it again, or copy its result

### `Numbers`

show numbers as decimals, fractions, in another base and so on, and with how many decimal places; results are worked out as closely

### `Functions and commands`

all of them, with a box to find one; a click shows its help

### `Help`

the topics of rhelp, calc's own help and the three manuals; rhelp, help and ? may also be typed

## Appearance

At the top are the language of the page, its colours and its width. The browser keeps these choices.

### `Language`

English, French, Spanish, Portuguese, Italian, German or Hebrew, at first that of the browser; help and error texts are in English

### `Colours`

those of the system, light, or dark

### `Width`

a column of limited width, or the whole screen

## Addresses

### `GET /`

the page

### `GET /api/functions`

the functions and commands as JSON, with name, usage and about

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

It answers only its own page and programs on this computer. A request that a browser sends for another web site is refused with status 403, and so is one for a name other than localhost, 127.0.0.1 or \[::1\]. Any program or user of this computer can still use it, so stop the server when it is not in use.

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
