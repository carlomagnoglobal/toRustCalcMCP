# fgetc

```text
fgetc(fd)
```

Read character from file.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetc(f)
"a"
> fclose(f)
```

`rhelp fgetc` shows this in `rcalc`; `help fgetc` shows calc's own text.

[All of them](README.md)
