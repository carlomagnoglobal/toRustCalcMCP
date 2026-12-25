# fputstr

```text
fputstr(fd,s,...)
```

Write strings, each ending in NUL.

## Example

```text
> f = fopen("notes.txt", "w")
> fputstr(f, "one", "two")
> fclose(f)
> fsize("notes.txt")
8
```

`rhelp fputstr` shows this in `rcalc`; `help fputstr` shows calc's own text.

[All of them](README.md)
