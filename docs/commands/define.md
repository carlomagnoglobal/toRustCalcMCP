# define

```text
define name(a, b = value) = expression;  define name(a) { ... }
```

Make a function.

## Example

```text
> define area(w, h = 2) = w * h
area(w,h) defined
> area(3)
6
> area(3, 5)
15
```

`rhelp define` shows this in `rcalc`; `help define` shows calc's own text.

[All of them](README.md)
