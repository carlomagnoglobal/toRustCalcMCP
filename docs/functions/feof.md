# feof

```text
feof(fd)
```

1 at end of file (alias for eof).

## Example

```text
> f = fopen("notes.txt", "w"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetc(f); feof(f)
1
> fclose(f)
```

`rhelp feof` shows this in `rcalc`; `help feof` shows calc's own text.

[All of them](README.md)
