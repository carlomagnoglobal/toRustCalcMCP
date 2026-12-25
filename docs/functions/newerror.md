# newerror

```text
newerror([text])
```

An error value with a number of its own for this text.

## Example

```text
> E = newerror("too small")
> E
Error E_20000
> strerror(E)
"too small"
```

`rhelp newerror` shows this in `rcalc`; `help newerror` shows calc's own text.

[All of them](README.md)
