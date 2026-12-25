# undefine

```text
undefine name ... or undefine * or undefine static name
```

Remove functions, all of them, or a static name.

## Example

```text
> define twice(x) = 2*x
twice(x) defined
> undefine twice
twice() undefined
> isdefined("twice")
0
```

`rhelp undefine` shows this in `rcalc`.

[All of them](README.md)
