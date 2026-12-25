# static

```text
static name [= value], ...
```

Declare variables that a function or file keeps.

## Example

```text
> define tick() { static n = 0; return ++n; }
tick() defined
> tick()
1
> tick()
2
```

`rhelp static` shows this in `rcalc`.

[All of them](README.md)
