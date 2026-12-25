# forall

```text
forall(list, "f")
```

Call the function f on every element.

## Example

```text
> define show2(x) { print x * 2; }
show2(x) defined
> forall(list(1, 2, 3), "show2")
2
4
6
```

`rhelp forall` shows this in `rcalc`; `help forall` shows calc's own text.

[All of them](README.md)
