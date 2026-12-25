# count

```text
count(h)
```

Count key-value pairs in hash.

```text
count(list,value)
```

Count occurrences of value.

## Example

```text
> define big(x) = x > 2
big(x) defined
> count(list(1, 2, 3, 4), "big")
2
> count(list(1, 2, 1), 1)
2
```

`rhelp count` shows this in `rcalc`; `help count` shows calc's own text.

[All of them](README.md)
