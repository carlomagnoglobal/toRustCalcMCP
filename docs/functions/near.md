# near

```text
near(x, y [,eps])
```

-1, 0 or 1 as |x-y| is less than, equal to or greater than eps.

## Example

```text
> near(1.001, 1, 0.01)
-1
> near(1.1, 1, 0.01)
1
```

`rhelp near` shows this in `rcalc`; `help near` shows calc's own text.

[All of them](README.md)
