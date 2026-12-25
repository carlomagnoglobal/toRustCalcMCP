# select

```text
select(list, "f")
```

The elements for which the function f is true.

## Example

```text
> define big(x) = x > 2
big(x) defined
> select(list(1, 2, 3, 4), "big")

list (2 elements, 2 nonzero):
	[[0]] = 3
	[[1]] = 4

```

`rhelp select` shows this in `rcalc`; `help select` shows calc's own text.

[All of them](README.md)
