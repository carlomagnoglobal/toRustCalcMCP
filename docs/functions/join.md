# join

```text
join(list, ...)
```

One list of the elements of several.

```text
join(assoc, sep)
```

The values of an association as text.

## Example

```text
> join(list(1, 2), list(3))

list (3 elements, 3 nonzero):
	[[0]] = 1
	[[1]] = 2
	[[2]] = 3

> A = assoc(); A[1] = "a"; A[2] = "b"
> join(A, "-")
"b-a"
```

`rhelp join` shows this in `rcalc`; `help join` shows calc's own text.

[All of them](README.md)
