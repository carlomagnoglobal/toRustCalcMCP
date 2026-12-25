# h2hms

```text
h2hms(x, h, m, s [,rnd])
```

Store x as hours, minutes and seconds, and give x mod 24.

## Example

```text
> h = m = s = 0
> h2hms(13.2575, h, m, s)
13.2575
> print h, m, s
13 15 27
```

`rhelp h2hms` shows this in `rcalc`; `help h2hms` shows calc's own text.

[All of them](README.md)
