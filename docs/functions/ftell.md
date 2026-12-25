# ftell

```text
ftell(fd)
```

Current file position (alias for tell).

## Example

```text
> f = fopen("notes.txt", "w")
> fputs(f, "abc"); ftell(f)
3
> fclose(f)
```

`rhelp ftell` shows this in `rcalc`; `help ftell` shows calc's own text.

[All of them](README.md)
