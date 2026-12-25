# obj

```text
obj type {elements};  obj type name [= {values}]
```

Declare a type of object, or make one.

## Example

```text
> obj point {x, y}
> obj point P = {3, 4}
> P.x + P.y
7
```

`rhelp obj` shows this in `rcalc`; `help obj` shows calc's own text.

[All of them](README.md)
