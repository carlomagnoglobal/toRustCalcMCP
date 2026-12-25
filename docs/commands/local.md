# local

```text
local name [= value], ...
```

Declare variables of a function.

## Example

```text
> define f(x) { local y = x + 1; return y * 2; }
f(x) defined
> f(4)
10
```

`rhelp local` shows this in `rcalc`.

[All of them](README.md)
