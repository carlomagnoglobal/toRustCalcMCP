# setbit

```text
setbit(s, n [,v])
```

Set bit n of a string, or clear it when v is 0.

## Example

```text
> S = "\0"
> setbit(S, 1)
> ord(S)
2
```

`rhelp setbit` shows this in `rcalc`.

[All of them](README.md)
