# modify

```text
modify(list, "f")
```

Replace each element by f(element).

## Example

```text
> define sq(x) = x^2
sq(x) defined
> L = list(1, 2, 3)
> modify(L, "sq")
> L

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 4
	[[2]] = 9

```

`rhelp modify` shows this in `rcalc`; `help modify` shows calc's own text.

[All of them](README.md)
