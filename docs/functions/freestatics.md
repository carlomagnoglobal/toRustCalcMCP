# freestatics

```text
freestatics()
```

Make the static variables of functions null.

## Example

```text
> define next() { static n; return ++n; }
next() defined
> next(); next()
1
2
> freestatics()
> next()
```

`rhelp freestatics` shows this in `rcalc`; `help freestatics` shows calc's own text.

[All of them](README.md)
