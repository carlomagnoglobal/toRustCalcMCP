# fgetline

```text
fgetline(fd)
```

Read a line without its newline.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\ntwo\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetline(f)
"one"
> fclose(f)
```

`rhelp fgetline` shows this in `rcalc`; `help fgetline` shows calc's own text.

[All of them](README.md)
