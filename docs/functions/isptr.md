# isptr

```text
isptr(x)
```

1 for an octet pointer, 2 for a value pointer, else 0.

## Example

```text
> x = 5; p = &x
> isptr(p)
2
```

`rhelp isptr` shows this in `rcalc`; `help isptr` shows calc's own text.

[All of them](README.md)
