# fflush

```text
fflush(fd)
```

Flush file buffer.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc")
> fflush(f)
> fsize("notes.txt")
3
> fclose(f)
```

`rhelp fflush` shows this in `rcalc`; `help fflush` shows calc's own text.

[All of them](README.md)
