# goto

```text
goto label
```

Go on at a label of the same function.

## Example

```text
> define f(n) { again: print n; if (--n > 0) goto again; }
f(n) defined
> f(2)
2
1
```

`rhelp goto` shows this in `rcalc`.

[All of them](README.md)
