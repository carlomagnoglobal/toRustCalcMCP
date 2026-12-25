# strscanf

```text
strscanf(s, fmt, x, ...)
```

Read a string by a format and store what it finds.

## Example

```text
> a = b = 0
> strscanf("x=5 y=7", "x=%d y=%d", a, b)
0
> print a, b
0 0
```

`rhelp strscanf` shows this in `rcalc`; `help strscanf` shows calc's own text.

[All of them](README.md)
